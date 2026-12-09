import Foundation

enum NoteBodyRole: String, Equatable {
    case note
    case user
    case assistant
}

struct NoteBodyItem: Equatable {
    var role: NoteBodyRole
    var text: String
}

enum NoteTextList {
    static func items(_ raw: String) -> [NoteBodyItem] {
        if let roleItems = decodeRoleItems(raw) {
            return roleItems
        }
        return decodePlain(raw).map { NoteBodyItem(role: .note, text: $0) }
    }

    static func decode(_ raw: String) -> [String] {
        items(raw).map(\.text)
    }

    static func encode(_ notes: [String]) -> String {
        encode(notes.map { NoteBodyItem(role: .note, text: $0) })
    }

    static func encode(_ notes: [NoteBodyItem]) -> String {
        let cleaned = notes.compactMap { item -> NoteBodyItem? in
            let text = item.text.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !text.isEmpty else { return nil }
            return NoteBodyItem(role: item.role, text: text)
        }
        guard !cleaned.isEmpty else { return "" }
        if cleaned.allSatisfy({ $0.role == .note }) {
            return encodePlain(cleaned.map(\.text))
        }
        let stored = cleaned.map { StoredNoteItem(role: $0.role.rawValue, text: $0.text) }
        guard let data = try? JSONEncoder().encode(stored),
              let json = String(data: data, encoding: .utf8) else {
            return encodePlain(cleaned.map(\.text))
        }
        return json
    }

    static func storageString(from text: String) -> String {
        encode(items(text))
    }

    static func appending(_ text: String, to raw: String) -> String {
        let extra = decodePlain(text).map { NoteBodyItem(role: .note, text: $0) }
        return encode(items(raw) + extra)
    }

    static func removingItem(at index: Int, from raw: String) -> String? {
        var notes = items(raw)
        guard notes.indices.contains(index) else { return nil }
        notes.remove(at: index)
        return encode(notes)
    }

    static func replacingItem(
        at index: Int, with text: String, from raw: String,
        expectedText: String? = nil, expectedCount: Int? = nil
    ) -> String? {
        var notes = items(raw)
        guard notes.indices.contains(index) else { return nil }
        if let expectedText, notes[index].text != expectedText { return nil }
        if let expectedCount, notes.count != expectedCount { return nil }
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return nil }
        notes[index].text = trimmed
        return encode(notes)
    }

    static func markdown(_ raw: String) -> String {
        let notes = decode(raw)
        guard !notes.isEmpty else { return "" }
        if notes.count == 1 { return notes[0] }
        return notes.map { "- \($0)" }.joined(separator: "\n")
    }

    static func plainSummary(_ raw: String) -> String {
        decode(raw).joined(separator: "\n")
    }

    static func editText(_ raw: String) -> String {
        decode(raw).joined(separator: "\n\n")
    }

    private static func encodePlain(_ notes: [String]) -> String {
        let cleaned = notes
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { !$0.isEmpty }
        guard !cleaned.isEmpty else { return "" }
        guard let data = try? JSONEncoder().encode(cleaned),
              let json = String(data: data, encoding: .utf8) else {
            return cleaned.joined(separator: "\n\n")
        }
        return json
    }

    private static func decodeRoleItems(_ raw: String) -> [NoteBodyItem]? {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let data = trimmed.data(using: .utf8),
              let stored = try? JSONDecoder().decode([StoredNoteItem].self, from: data),
              !stored.isEmpty
        else { return nil }
        let items = stored.compactMap { item -> NoteBodyItem? in
            let text = item.text.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !text.isEmpty else { return nil }
            let role = NoteBodyRole(rawValue: item.role) ?? .note
            return NoteBodyItem(role: role, text: text)
        }
        return items.isEmpty ? nil : items
    }

    private static func decodePlain(_ raw: String) -> [String] {
        decodePlain(raw, depth: 0)
    }

    private static func decodePlain(_ raw: String, depth: Int) -> [String] {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return [] }
        guard let data = trimmed.data(using: .utf8) else { return [trimmed] }
        if let decoded = try? JSONDecoder().decode([String].self, from: data) {
            let cleaned = decoded
                .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
                .filter { !$0.isEmpty }
            guard depth < 2 else { return cleaned }
            return cleaned.flatMap { decodePlain($0, depth: depth + 1) }
        }
        if depth < 2,
           let decoded = try? JSONDecoder().decode(String.self, from: data),
           decoded != trimmed {
            return decodePlain(decoded, depth: depth + 1)
        }
        return [trimmed]
    }
}

private struct StoredNoteItem: Codable {
    var role: String
    var text: String
}

enum GuideSavedNote {
    static func storage(userText: String?, assistantText: String) -> String? {
        let assistant = assistantText.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !assistant.isEmpty else { return nil }
        if let userText, isTypedQuestion(userText) {
            return NoteTextList.encode([
                NoteBodyItem(role: .user, text: userText),
                NoteBodyItem(role: .assistant, text: assistant)
            ])
        }
        return NoteTextList.encode([assistant])
    }

    static func isTypedQuestion(_ text: String) -> Bool {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed.isEmpty || trimmed == "直接解释" { return false }
        if trimmed.hasPrefix("直接解释\n\n图片：") { return false }
        return true
    }
}
