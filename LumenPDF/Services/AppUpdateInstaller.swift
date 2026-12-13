import AppKit
import CryptoKit
import Foundation

enum AppUpdateInstallFailure: Error {
    case untrustedURL
    case downloadFailed(String)
    case checksumMismatch
    case mountFailed(publishedToDownloads: Bool)
    case bundleMissing
    case versionMismatch
    case locationBlocked(AppInstallBlock, publishedToDownloads: Bool)
    case replaceFailed
    case cancelled
}

enum AppUpdateInstaller {
    private static let session = InstallSession()

    static func begin() {
        session.begin()
    }

    static func cancel() {
        session.cancel()
    }

    static func install(
        payload: UpdatePayload,
        facts: BundleLocationFacts,
        onProgress: @escaping @Sendable (Double) -> Void
    ) async throws -> Bool {
        try await Task.detached(priority: .userInitiated) {
            try await session.install(payload: payload, facts: facts, onProgress: onProgress)
        }.value
    }
}

private final class InstallSession: @unchecked Sendable {
    private let lock = NSLock()
    private var cancelled = false

    func cancel() {
        lock.lock()
        cancelled = true
        lock.unlock()
        BridgeService.shared.cancelAppUpdateDownload()
    }

    func begin() {
        lock.lock()
        cancelled = false
        lock.unlock()
        BridgeService.shared.beginAppUpdateDownload()
    }

    func install(
        payload: UpdatePayload,
        facts: BundleLocationFacts,
        onProgress: @escaping @Sendable (Double) -> Void
    ) async throws -> Bool {
        let root = stagingRoot(for: payload.version)
        try? FileManager.default.removeItem(at: root)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let imageURL = root.appendingPathComponent(payload.diskImageName)
        do {
            try await download(payload, to: imageURL, onProgress: onProgress)
            try throwIfCancelled()
            let digest = try UpdateDigest.sha256Hex(of: imageURL)
            guard digest == payload.sha256.lowercased() else {
                try? FileManager.default.removeItem(at: imageURL)
                throw AppUpdateInstallFailure.checksumMismatch
            }
            try throwIfCancelled()
            if case let .blocked(reason) = AppInstallLocationPolicy.decide(facts) {
                let published = await publishDiskImage(at: imageURL, name: payload.diskImageName)
                throw AppUpdateInstallFailure.locationBlocked(reason, publishedToDownloads: published)
            }
            try await stageInstalledApp(from: imageURL, version: payload.version, root: root)
            try throwIfCancelled()
            let staged = root.appendingPathComponent("LumenPDF.app", isDirectory: true)
            try launchSwap(target: facts.bundlePath, staged: staged)
            return true
        } catch let failure as AppUpdateInstallFailure {
            throw failure
        } catch {
            throw AppUpdateInstallFailure.downloadFailed("")
        }
    }

    private func throwIfCancelled() throws {
        lock.lock()
        let cancelled = self.cancelled
        lock.unlock()
        if cancelled {
            throw AppUpdateInstallFailure.cancelled
        }
    }

    private func download(
        _ payload: UpdatePayload,
        to destination: URL,
        onProgress: @escaping @Sendable (Double) -> Void
    ) async throws {
        guard URL(string: payload.downloadURL) != nil,
              BridgeService.shared.isOfficialReleaseAssetURL(
                payload.downloadURL, fileName: payload.diskImageName) else {
            throw AppUpdateInstallFailure.untrustedURL
        }
        try throwIfCancelled()
        do {
            try await BridgeService.shared.downloadAppUpdate(
                url: payload.downloadURL,
                fileName: payload.diskImageName,
                destinationPath: destination.path,
                expectedBytes: payload.sizeBytes,
                expectedSha256: payload.sha256,
                onProgress: onProgress
            )
        } catch let error as UpdateDownloadError {
            throw Self.installFailure(error)
        } catch let failure as AppUpdateInstallFailure {
            throw failure
        } catch {
            throw AppUpdateInstallFailure.downloadFailed(error.localizedDescription)
        }
    }

    private static func installFailure(_ error: UpdateDownloadError) -> AppUpdateInstallFailure {
        switch error {
        case .UntrustedUrl:
            return .untrustedURL
        case .Cancelled:
            return .cancelled
        case .ChecksumMismatch:
            return .checksumMismatch
        case .Failed(let detail):
            return .downloadFailed(detail)
        }
    }

    private func stageInstalledApp(from imageURL: URL, version: String, root: URL) async throws {
        let attached = runCommand(
            "/usr/bin/hdiutil",
            ["attach", "-nobrowse", "-readonly", "-plist", imageURL.path]
        )
        guard attached.status == 0,
              let plist = try? PropertyListSerialization.propertyList(from: attached.output, options: [], format: nil),
              let mount = DiskImageAttach.mountPoint(in: plist) else {
            let published = await publishDiskImage(at: imageURL, name: imageURL.lastPathComponent)
            throw AppUpdateInstallFailure.mountFailed(publishedToDownloads: published)
        }
        defer { detach(mount) }

        let source = URL(fileURLWithPath: mount, isDirectory: true)
            .appendingPathComponent("LumenPDF.app", isDirectory: true)
        let executable = source.appendingPathComponent("Contents/MacOS/LumenPDF")
        guard FileManager.default.fileExists(atPath: executable.path),
              shortVersion(ofApp: source) == version else {
            if shortVersion(ofApp: source) == nil || !FileManager.default.fileExists(atPath: executable.path) {
                throw AppUpdateInstallFailure.bundleMissing
            }
            throw AppUpdateInstallFailure.versionMismatch
        }

        let staged = root.appendingPathComponent("LumenPDF.app", isDirectory: true)
        if FileManager.default.fileExists(atPath: staged.path) {
            try FileManager.default.removeItem(at: staged)
        }
        let copied = runCommand("/usr/bin/ditto", [source.path, staged.path])
        guard copied.status == 0 else {
            throw AppUpdateInstallFailure.replaceFailed
        }
    }

    private func launchSwap(target: String, staged: URL) throws {
        let script = staged.deletingLastPathComponent().appendingPathComponent("swap.sh")
        try AppUpdateSwapScript.contents.write(to: script, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: script.path)
        let log = try prepareLog()
        // Launch a process-group-detached helper. Keeping an `Process` child would
        // let the updater die with this app before it can replace the bundle.
        let command = """
        /usr/bin/nohup /bin/bash "$1" "$2" "$3" "$4" >> "$5" 2>&1 &
        """
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/bin/bash")
        process.arguments = [
            "-c",
            command,
            "--",
            script.path,
            String(ProcessInfo.processInfo.processIdentifier),
            target,
            staged.path,
            log.path
        ]
        process.standardOutput = FileHandle.nullDevice
        process.standardError = FileHandle.nullDevice
        process.standardInput = FileHandle.nullDevice
        do {
            try process.run()
            process.waitUntilExit()
        } catch {
            throw AppUpdateInstallFailure.replaceFailed
        }
        guard process.terminationStatus == 0 else {
            throw AppUpdateInstallFailure.replaceFailed
        }
    }

    private func publishDiskImage(at source: URL, name: String) async -> Bool {
        guard let downloads = FileManager.default.urls(for: .downloadsDirectory, in: .userDomainMask).first else {
            return false
        }
        let destination = downloads.appendingPathComponent(name)
        let published: URL
        do {
            if FileManager.default.fileExists(atPath: destination.path) {
                try FileManager.default.removeItem(at: destination)
            }
            try FileManager.default.copyItem(at: source, to: destination)
            published = destination
        } catch {
            published = source
            await MainActor.run {
                NSWorkspace.shared.activateFileViewerSelecting([published])
            }
            return false
        }
        await MainActor.run {
            NSWorkspace.shared.activateFileViewerSelecting([published])
        }
        return true
    }

    private func stagingRoot(for version: String) -> URL {
        let safe = version.filter { $0.isNumber || $0 == "." }
        let name = safe.isEmpty ? "LumenPDF-update" : "LumenPDF-update-\(safe)"
        return FileManager.default.temporaryDirectory.appendingPathComponent(name, isDirectory: true)
    }

    private func prepareLog() throws -> URL {
        let base = FileManager.default.urls(for: .libraryDirectory, in: .userDomainMask).first
            ?? URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
        let directory = base.appendingPathComponent("Logs/LumenPDF", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let log = directory.appendingPathComponent("update.log")
        if !FileManager.default.fileExists(atPath: log.path) {
            FileManager.default.createFile(atPath: log.path, contents: nil)
        }
        return log
    }

    private func detach(_ mount: String) {
        let quiet = runCommand("/usr/bin/hdiutil", ["detach", mount, "-quiet"])
        if quiet.status != 0 {
            _ = runCommand("/usr/bin/hdiutil", ["detach", mount, "-force"])
        }
    }

    private func shortVersion(ofApp app: URL) -> String? {
        let plistURL = app.appendingPathComponent("Contents/Info.plist")
        guard let data = try? Data(contentsOf: plistURL),
              let object = try? PropertyListSerialization.propertyList(from: data, options: [], format: nil),
              let plist = object as? [String: Any],
              let version = plist["CFBundleShortVersionString"] as? String else {
            return nil
        }
        let trimmed = version.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? nil : trimmed
    }

    private func runCommand(_ launchPath: String, _ arguments: [String]) -> CommandResult {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: launchPath)
        process.arguments = arguments
        let stdout = Pipe()
        process.standardOutput = stdout
        process.standardError = Pipe()
        do {
            try process.run()
        } catch {
            return CommandResult(status: 1, output: Data())
        }
        process.waitUntilExit()
        return CommandResult(
            status: process.terminationStatus,
            output: stdout.fileHandleForReading.readDataToEndOfFile()
        )
    }
}

private struct CommandResult {
    var status: Int32
    var output: Data
}

private enum UpdateDigest {
    static func sha256Hex(of file: URL) throws -> String {
        let handle = try FileHandle(forReadingFrom: file)
        defer { try? handle.close() }
        var hasher = SHA256()
        while true {
            let data = try handle.read(upToCount: 1024 * 1024) ?? Data()
            if data.isEmpty {
                break
            }
            hasher.update(data: data)
        }
        return hasher.finalize().map { String(format: "%02x", $0) }.joined()
    }
}
