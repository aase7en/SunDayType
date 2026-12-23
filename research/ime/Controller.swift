import Cocoa
import InputMethodKit
import Carbon

// Research prototype. The synthetic harness never instantiates this controller.
// A separately compiled bundle has an explicit local arming gate; no source
// registration/selection/install code is provided.
@objc(SunDayTypePilotController)
final class PilotController: IMKInputController {
    private var composition = Composition()
    private var owner: ObjectIdentifier?
    private var markProof: MarkProof?
    private var activeClient: ObjectIdentifier?

    private func permitted(_ sender: Any?) -> (IMKTextInput, ObjectIdentifier)? {
        // Never inspect event text or query document ranges until this check.
        guard Thread.isMainThread, PilotGate.currentBundleArmed(),
              !IsSecureEventInputEnabled(), let sender,
              let input = sender as? IMKTextInput else { return nil }
        let object = sender as AnyObject
        guard Admission.allows(bundleID: input.bundleIdentifier(), secureInput: false,
                               unicode: input.supportsUnicode(), mainThread: true) else { return nil }
        return (input, ObjectIdentifier(object))
    }

    private func abandon() { composition.abortWithoutWriting(); markProof = nil; owner = nil }

    override func activateServer(_ sender: Any!) {
        super.activateServer(sender)
        composition.resetSession(); markProof = nil; owner = nil; activeClient = nil
        guard let (input, id) = permitted(sender) else { return }
        activeClient = id
        // Session-level US physical mapping override, only once selected by the
        // user and admitted to TextEdit. Never changes the global TIS selection.
        input.overrideKeyboard(withKeyboardNamed: "com.apple.keylayout.US")
    }

    // Admission additionally verifies ownership of the exact mark and a caret
    // immediately after it. No surrounding text is read and no range is guessed.
    private func checkedClient(_ sender: Any?) -> (IMKTextInput, ObjectIdentifier, NSRange)? {
        guard let (input, id) = permitted(sender), id == activeClient,
              !IsSecureEventInputEnabled() else { abandon(); return nil }
        let selected = input.selectedRange(), marked = input.markedRange()
        guard !IsSecureEventInputEnabled() else { abandon(); return nil }
        if composition.hasMark {
            guard owner == id, let proof = markProof,
                  proof.matches(selected: selected, marked: marked) else { abandon(); return nil }
        } else {
            guard markProof == nil, MarkProof.canBegin(selected: selected, marked: marked) else { abandon(); return nil }
        }
        return (input,id,selected)
    }

    // No delayed callbacks or simulated keypresses. Every client write is
    // synchronous and bounded by the checked session. If host mark reporting
    // changes after a write, stop; do not issue retries or duplicate events.
    private func apply(_ decision: IMEDecision, to input: IMKTextInput, id: ObjectIdentifier,
                       selected: NSRange) -> Bool {
        guard Thread.isMainThread, PilotGate.currentBundleArmed(),
              !IsSecureEventInputEnabled() else { abandon(); return false }
        let standard = NSRange(location:NSNotFound,length:0)
        switch decision {
        case .pass: return false
        case .mark(let text):
            let location = markProof?.location ?? selected.location
            let expected = MarkProof(location: location, length: text.utf16.count)
            input.setMarkedText(text, selectionRange: NSRange(location:expected.length,length:0), replacementRange: standard)
            if !IsSecureEventInputEnabled(), expected.matches(selected: input.selectedRange(), marked: input.markedRange()) {
                owner = id; markProof = expected
            } else {
                abandon() // host must finish/cancel its own mark; no speculative repair.
            }
            return true  // already issued one write; do not send event twice.
        case .insertLiteral(let text):
            guard owner == nil, markProof == nil, !composition.hasMark else { abandon(); return false }
            input.insertText(text, replacementRange: standard)
            return true
        case .clearOwnedMark:
            guard owner == id && markProof != nil else { abandon(); return false }
            input.insertText("", replacementRange: standard)
            markProof = nil; owner = nil; return true
        case .commit(let text, let pass):
            guard owner == id && markProof != nil else { abandon(); return false }
            input.insertText(text, replacementRange: standard)
            markProof = nil; owner = nil
            return !pass
        }
    }

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let (input,id,selected) = checkedClient(sender), let event, event.type == .keyDown else { return false }
        let action: IMEInput
        let modifiers = event.modifierFlags.intersection([.command,.control,.option,.function])
        if !modifiers.isEmpty { action = .interrupt }
        else if event.keyCode == UInt16(kVK_Delete) { action = .backspace }
        else if event.keyCode == UInt16(kVK_Space) { action = .space }
        else if [kVK_Return,kVK_Tab,kVK_Escape,kVK_LeftArrow,kVK_RightArrow,kVK_UpArrow,kVK_DownArrow,kVK_Home,kVK_End,kVK_PageUp,kVK_PageDown,kVK_ForwardDelete,kVK_ANSI_KeypadEnter].contains(Int(event.keyCode)) {
            action = .interrupt
        } else if let key = event.characters, !key.isEmpty { action = .text(key) }
        else { action = .interrupt }
        return apply(composition.step(action, admitted: true), to: input, id: id, selected: selected)
    }

    override func commitComposition(_ sender: Any!) {
        guard composition.hasMark, let (input,id,selected) = checkedClient(sender) else { abandon(); return }
        // Interrupts never auto-correct unseen text. Commit original reading.
        _ = apply(composition.step(.focusCommit, admitted: true), to: input, id: id, selected: selected)
    }
    override func deactivateServer(_ sender: Any!) {
        commitComposition(sender)
        abandon(); activeClient = nil
        super.deactivateServer(sender)
    }
    override func inputControllerWillClose() {
        abandon(); activeClient = nil
        super.inputControllerWillClose()
    }

    override func menu() -> NSMenu! {
        let m = NSMenu()
        let en = NSMenuItem(title:"SunDayType Pilot: English", action:#selector(chooseEnglish(_:)), keyEquivalent:"")
        let th = NSMenuItem(title:"SunDayType Pilot: ไทย", action:#selector(chooseThai(_:)), keyEquivalent:"")
        en.target = self; th.target = self
        en.state = composition.preferred == .english ? .on : .off
        th.state = composition.preferred == .thai ? .on : .off
        en.isEnabled = !composition.hasMark; th.isEnabled = !composition.hasMark
        m.addItem(en); m.addItem(th)
        return m
    }
    @objc private func chooseEnglish(_ sender: Any?) { composition.choose(.english) }
    @objc private func chooseThai(_ sender: Any?) { composition.choose(.thai) }
}
