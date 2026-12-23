import Foundation

// Experimental state reducer for a user-selected input source. The only
// text retained is its current uncommitted token. No I/O or telemetry.
enum Reading: UInt32 { case english = 1, thai = 0 }
enum IMEInput { case text(String), backspace, space, interrupt, focusCommit }
enum IMEDecision: Equatable {
    case pass
    case mark(String)
    case clearOwnedMark
    case insertLiteral(String)
    case commit(String, passThrough: Bool)
}

struct Admission {
    static func allows(bundleID: String?, secureInput: Bool, unicode: Bool, mainThread: Bool) -> Bool {
        // Deliberately narrow for a supervised synthetic future TextEdit pilot.
        mainThread && !secureInput && unicode && bundleID == "com.apple.TextEdit"
    }
}

struct MarkProof: Equatable {
    let location: Int
    let length: Int

    static func canBegin(selected: NSRange, marked: NSRange) -> Bool {
        selected.location >= 0 && selected.location != NSNotFound && selected.length == 0 &&
            marked.location >= 0 && marked.length == 0
    }

    func matches(selected: NSRange, marked: NSRange) -> Bool {
        guard location >= 0, location != NSNotFound, length > 0,
              length <= Int.max - location else { return false }
        return marked.location == location && marked.length == length &&
            selected.location == location + length && selected.length == 0
    }
}

func imeConvert(_ text: String, mode: UInt32) -> String? {
    // Input method is token-scoped, stricter than the existing app bridge.
    guard text.utf8.count <= 256, !text.utf8.contains(0) else { return nil }
    return text.withCString { raw in
        guard let pointer = sdt_convert(raw, mode) else { return nil }
        defer { sdt_free(pointer) }
        return String(validatingUTF8: pointer)
    }
}

struct Composition {
    private(set) var preferred: Reading = .english
    private(set) var rawKeys = ""
    private(set) var suppressUntilBoundary = false
    var hasMark: Bool { !rawKeys.isEmpty }

    mutating func choose(_ reading: Reading) {
        // The caller must finish the current composition before switching.
        guard rawKeys.isEmpty else { return }
        preferred = reading
        suppressUntilBoundary = false
    }
    mutating func resetSession() { rawKeys = ""; preferred = .english; suppressUntilBoundary = false }
    mutating func abortWithoutWriting() { rawKeys = ""; suppressUntilBoundary = false }

    private func displayed() -> String {
        guard preferred == .thai else { return rawKeys }
        return imeConvert(rawKeys, mode: Reading.thai.rawValue) ?? rawKeys
    }
    private func literalThai(_ text: String) -> String? {
        guard preferred == .thai, text.utf8.count == 1, let byte = text.utf8.first,
              (33...126).contains(byte) else { return nil }
        return imeConvert(text, mode: Reading.thai.rawValue)
    }
    private static func isCandidateKey(_ text: String) -> Bool {
        guard text.utf8.count == 1, let byte = text.utf8.first else { return false }
        // Only QWERTY letters and common Kedmanee punctuation positions;
        // do not treat digits, @, underscore, slash, modifiers as candidate data.
        return (65...90).contains(byte) || (97...122).contains(byte) ||
            [UInt8(59), 44, 46, 91, 93, 39].contains(byte)
    }

    mutating func step(_ input: IMEInput, admitted: Bool) -> IMEDecision {
        guard admitted else { abortWithoutWriting(); return .pass }
        switch input {
        case .space:
            suppressUntilBoundary = false
            guard hasMark else { return .pass }
            let original = displayed()
            let candidate = imeConvert(original, mode: 2) ?? original
            if candidate != original {
                let hasThai = candidate.unicodeScalars.contains { (0x0e01...0x0e4e).contains($0.value) }
                preferred = hasThai ? .thai : .english
            }
            rawKeys = ""
            return .commit(candidate + " ", passThrough: false)
        case .backspace:
            guard hasMark else { return .pass }
            rawKeys.removeLast()
            return hasMark ? .mark(displayed()) : .clearOwnedMark
        case .interrupt, .focusCommit:
            suppressUntilBoundary = false
            guard hasMark else { return .pass }
            let original = displayed(); rawKeys = ""
            return .commit(original, passThrough: true)
        case .text(let key):
            guard !suppressUntilBoundary else {
                // Explicit Thai reading still maps physical keys, even if this
                // token is excluded from automatic suggestions. No extra buffer.
                return literalThai(key).map(IMEDecision.insertLiteral) ?? .pass
            }
            guard Self.isCandidateKey(key), rawKeys.utf8.count < 24 else {
                suppressUntilBoundary = true
                let literal = literalThai(key)
                guard hasMark else { return literal.map(IMEDecision.insertLiteral) ?? .pass }
                let original = displayed(); rawKeys = ""
                if let literal { return .commit(original + literal, passThrough: false) }
                return .commit(original, passThrough: true)
            }
            rawKeys.append(key)
            return .mark(displayed())
        }
    }
}
