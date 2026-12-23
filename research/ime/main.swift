import Foundation

// This executable is deliberately a synthetic test harness, not an input
// method server. There is no production entrypoint, installation, or registration.
var passed = 0
var failed = 0
func check(_ condition: @autoclosure () -> Bool, _ name: String) {
    if condition() { passed += 1; print("PASS \(name)") }
    else { failed += 1; print("FAIL \(name)") }
}
func feed(_ string: String, _ s: inout Composition) { for c in string { _ = s.step(.text(String(c)), admitted: true) } }
let noMark = NSRange(location:NSNotFound,length:0)
check(NSClassFromString(PilotGate.controllerName) == PilotController.self,"compiled controller exact Objective-C lookup without instantiation")
check(Admission.allows(bundleID:"com.apple.TextEdit",secureInput:false,unicode:true,mainThread:true),"admit explicit TextEdit")
check(!Admission.allows(bundleID:"com.apple.TextEdit",secureInput:true,unicode:true,mainThread:true),"deny secure input")
check(!Admission.allows(bundleID:"com.apple.Safari",secureInput:false,unicode:true,mainThread:true),"deny browser")
check(!Admission.allows(bundleID:"com.apple.Terminal",secureInput:false,unicode:true,mainThread:true),"deny terminal")
check(!Admission.allows(bundleID:nil,secureInput:false,unicode:true,mainThread:true),"deny unknown client")
check(!Admission.allows(bundleID:"com.apple.TextEdit",secureInput:false,unicode:false,mainThread:true),"deny non-unicode client")
check(!Admission.allows(bundleID:"com.apple.TextEdit",secureInput:false,unicode:true,mainThread:false),"deny non-main callback")
check(MarkProof.canBegin(selected:NSRange(location:5,length:0),marked:noMark),"begin at known caret")
check(!MarkProof.canBegin(selected:NSRange(location:5,length:2),marked:noMark),"deny non-empty selection")
check(!MarkProof.canBegin(selected:noMark,marked:noMark),"deny unknown caret")
check(!MarkProof.canBegin(selected:NSRange(location:5,length:0),marked:NSRange(location:NSNotFound,length:NSNotFound)),"deny unsupported marked-range reporting")
check(!MarkProof.canBegin(selected:NSRange(location:-1,length:0),marked:noMark),"deny invalid negative caret")
check(!MarkProof.canBegin(selected:NSRange(location:5,length:0),marked:NSRange(location:4,length:1)),"deny foreign composition")
let proof = MarkProof(location:5,length:6)
check(proof.matches(selected:NSRange(location:11,length:0),marked:NSRange(location:5,length:6)),"exact mark and caret")
check(!proof.matches(selected:NSRange(location:10,length:0),marked:NSRange(location:5,length:6)),"deny moved caret")
check(!proof.matches(selected:NSRange(location:11,length:0),marked:NSRange(location:4,length:7)),"deny changed mark")
check(!proof.matches(selected:noMark,marked:noMark),"deny unknown mark")
var c = Composition()
feed("l;ylfu", &c)
check(c.step(.space,admitted:true) == .commit("สวัสดี ",passThrough:false),"wrong English keys auto commit Thai")
check(c.preferred == .thai,"switch internal reading to Thai")
feed("hello",&c)
check(c.step(.space,admitted:true) == .commit("hello ",passThrough:false),"wrong Thai reading auto commit English")
check(c.preferred == .english,"switch internal reading to English")
feed("hello", &c)
check(c.step(.space,admitted:true) == .commit("hello ",passThrough:false),"correct English preserved")
feed("l;ylfu", &c)
check(c.step(.focusCommit,admitted:true) == .commit("l;ylfu",passThrough:true),"focus commit never autocorrects")
feed("l;ylfu", &c)
check(c.step(.text("x"),admitted:false) == .pass && c.rawKeys.isEmpty,"security gate clears without write")
check(c.step(.space,admitted:true) == .pass,"no stale commit after gate")
check(c.step(.text("l"),admitted:true) == .mark("l"),"new composition after safe context")
check(c.step(.backspace,admitted:true) == .clearOwnedMark && !c.hasMark,"backspace removes last owned mark")
check(c.step(.backspace,admitted:true) == .pass,"empty backspace passes")
feed("l;ylfux", &c)
check(c.step(.backspace,admitted:true) == .mark("l;ylfu"),"backspace edits only current token")
check(c.step(.space,admitted:true) == .commit("สวัสดี ",passThrough:false),"reduced token converts")
c.choose(.english); feed("l;ylfu",&c)
check(c.step(.interrupt,admitted:true) == .commit("l;ylfu",passThrough:true),"shortcut/navigation flushes raw and passes")
feed("a",&c)
check(c.step(.text("1"),admitted:true) == .commit("a",passThrough:true),"numeric token flushes without correction")
check(c.step(.text("b"),admitted:true) == .pass,"suppressed token tail not recaptured")
check(c.step(.space,admitted:true) == .pass && !c.suppressUntilBoundary,"boundary resets suppression")
feed(String(repeating:"a",count:24),&c)
check(c.step(.text("b"),admitted:true) == .commit(String(repeating:"a",count:24),passThrough:true),"24-key buffer bound")
check(c.step(.text("c"),admitted:true) == .pass,"oversize tail pass")
c.resetSession(); c.choose(.thai); feed("l;ylfu",&c)
check(c.step(.space,admitted:true) == .commit("สวัสดี ",passThrough:false),"correct Thai preserved in preferred reading")
c.resetSession(); feed("l;ylfu",&c); c.choose(.thai)
check(c.preferred == .english,"cannot switch reading while mark active")
c.resetSession()
check(c.rawKeys.isEmpty && c.preferred == .english && !c.suppressUntilBoundary,"session reset clears state")
c.choose(.thai); feed("l", &c)
check(c.step(.text("4"),admitted:true) == .commit("สภ",passThrough:false),"Thai mode retains physical mapping on excluded key")
check(c.step(.text("a"),admitted:true) == .insertLiteral("ฟ"),"Thai suppressed tail maps without buffering")
check(c.step(.space,admitted:true) == .pass && !c.suppressUntilBoundary,"Thai suppressed boundary resumes composition")
// Render the composition logically for synthetic complete keyboard coverage.
var allMapped = true
for byte in UInt8(33)...UInt8(126) {
    var isolated = Composition(); isolated.choose(.thai)
    let key = String(UnicodeScalar(byte))
    let expected = imeConvert(key,mode:0)
    let action = isolated.step(.text(key),admitted:true)
    switch action {
    case .mark(let value), .insertLiteral(let value): allMapped = allMapped && value == expected
    default: allMapped = false
    }
}
check(allMapped,"all 94 printable physical positions in explicit Thai reading")
print("SunDayType selected-source synthetic harness: \(passed)/\(passed+failed)")
exit(failed == 0 ? 0 : 1)
