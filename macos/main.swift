import AppKit

// Purely explicit input. This shell does not observe keyboard events outside
// its own window, request Accessibility, or touch the clipboard on startup.
func conversion(_ text: String, _ mode: UInt32) -> String? {
    guard text.utf8.count <= 1_048_576, !text.utf8.contains(0) else { return nil }
    return text.withCString { raw in
        guard let converted = sdt_convert(raw, mode) else { return nil }
        defer { sdt_free(converted) }
        return String(validatingUTF8: converted)
    }
}

if CommandLine.arguments.contains("--self-test") {
    let cases: [(String, UInt32, String)] = [
        ("l;ylfu", 0, "สวัสดี"), ("แนพพำแะ", 1, "correct"),
        ("l;ylfu แนพพำแะ", 2, "สวัสดี correct"),
        ("hello สวัสดี", 2, "hello สวัสดี"),
        ("user@example.invalid", 2, "user@example.invalid"),
        ("l;ylfu\n🙂", 0, "สวัสดี\n🙂")
    ]
    let count = cases.filter { conversion($0.0, $0.1) == $0.2 }.count
    let invalid = conversion("x", 99) == nil && conversion("a\u{0}b", 0) == nil
    print("SunDayType native bridge: \(count)/\(cases.count), invalid input: \(invalid ? "PASS" : "FAIL")")
    exit(count == cases.count && invalid ? 0 : 1)
}
if CommandLine.arguments.contains("--version") { print("SunDayType 0.1.0"); exit(0) }

final class App: NSObject, NSApplicationDelegate, NSWindowDelegate, NSTextViewDelegate {
    private var status: NSStatusItem!
    private var window: NSWindow!
    private let source = NSTextView()
    private let result = NSTextView()
    private let mode = NSSegmentedControl(labels: ["แนะนำ / Suggest", "EN → TH", "TH → EN"], trackingMode: .selectOne, target: nil, action: nil)
    private let feedback = NSTextField(labelWithString: "พร้อมใช้งานแบบออฟไลน์")

    func applicationDidFinishLaunching(_ note: Notification) {
        status = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        status.button?.title = "☀︎ Aก"
        status.button?.toolTip = "SunDayType — Thai / English layout"
        let menu = NSMenu()
        menu.addItem(withTitle: "SunDayType — เปิดหน้าต่าง", action: #selector(showWindow), keyEquivalent: "o").target = self
        menu.addItem(.separator())
        menu.addItem(withTitle: "ล้างข้อความและปิด", action: #selector(clearAndClose), keyEquivalent: "w").target = self
        menu.addItem(withTitle: "ออก / Quit", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        status.menu = menu
        NSApp.servicesProvider = self
        makeWindow()
        showWindow()
    }

    private func makeWindow() {
        window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 730, height: 570), styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        window.title = "SunDayType"
        window.minSize = NSSize(width: 560, height: 460)
        window.isReleasedWhenClosed = false
        window.delegate = self
        window.center()
        let root = NSView()
        window.contentView = root
        let brand = NSTextField(labelWithString: "☀︎  SunDayType")
        brand.font = .systemFont(ofSize: 28, weight: .semibold)
        let subtitle = NSTextField(wrappingLabelWithString: "แก้ปัญหาพิมพ์ผิดภาษาไทย–อังกฤษ โดยไม่ต้องพิมพ์ใหม่")
        subtitle.font = .systemFont(ofSize: 14)
        subtitle.textColor = .secondaryLabelColor
        mode.selectedSegment = 0
        mode.target = self; mode.action = #selector(refresh)
        mode.segmentDistribution = .fillEqually
        source.delegate = self
        for view in [source, result] {
            view.font = .systemFont(ofSize: 17)
            view.isRichText = false
            view.isAutomaticSpellingCorrectionEnabled = false
            view.isAutomaticQuoteSubstitutionEnabled = false
            view.isAutomaticDashSubstitutionEnabled = false
            view.isAutomaticTextReplacementEnabled = false
            view.textContainerInset = NSSize(width: 12, height: 12)
            view.isVerticallyResizable = true
            view.isHorizontallyResizable = false
            view.textContainer?.widthTracksTextView = true
            view.autoresizingMask = [.width]
        }
        result.isEditable = false
        let sourceScroll = scroll(source), resultScroll = scroll(result)
        let labels = [caption("ข้อความที่พิมพ์ผิด / Input"), caption("ดูผลก่อนนำไปใช้ / Preview")]
        let copy = NSButton(title: "คัดลอกผล / Copy", target: self, action: #selector(copyResult))
        copy.bezelStyle = .rounded; copy.keyEquivalent = "\r"
        let clear = NSButton(title: "ล้าง / Clear", target: self, action: #selector(clearText))
        clear.bezelStyle = .rounded
        let buttons = NSStackView(views: [feedback, NSView(), clear, copy]); buttons.orientation = .horizontal; buttons.spacing = 8
        let detail = NSTextField(wrappingLabelWithString: "ไม่ส่งข้อความออกจากเครื่อง • ไม่บันทึกประวัติ • โหมดแนะนำ v0.1 รู้จักเฉพาะคำในพจนานุกรมเริ่มต้น")
        detail.font = .systemFont(ofSize: 11); detail.textColor = .secondaryLabelColor
        let stack = NSStackView(views: [brand, subtitle, mode, labels[0], sourceScroll, labels[1], resultScroll, buttons, detail])
        stack.orientation = .vertical; stack.alignment = .leading; stack.spacing = 9
        root.addSubview(stack); stack.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: root.leadingAnchor, constant: 22),
            stack.trailingAnchor.constraint(equalTo: root.trailingAnchor, constant: -22),
            stack.topAnchor.constraint(equalTo: root.topAnchor, constant: 20),
            stack.bottomAnchor.constraint(equalTo: root.bottomAnchor, constant: -18),
            sourceScroll.widthAnchor.constraint(equalTo: stack.widthAnchor), resultScroll.widthAnchor.constraint(equalTo: stack.widthAnchor),
            sourceScroll.heightAnchor.constraint(greaterThanOrEqualToConstant: 110), resultScroll.heightAnchor.constraint(greaterThanOrEqualToConstant: 110),
            sourceScroll.heightAnchor.constraint(equalTo: resultScroll.heightAnchor),
            mode.widthAnchor.constraint(equalTo: stack.widthAnchor), buttons.widthAnchor.constraint(equalTo: stack.widthAnchor),
            detail.widthAnchor.constraint(equalTo: stack.widthAnchor)
        ])
        feedback.font = .systemFont(ofSize: 12)
        feedback.textColor = .secondaryLabelColor
    }
    private func caption(_ title: String) -> NSTextField {
        let l = NSTextField(labelWithString: title); l.font = .systemFont(ofSize: 12, weight: .semibold); return l
    }
    private func scroll(_ doc: NSTextView) -> NSScrollView {
        let s = NSScrollView(); s.borderType = .bezelBorder; s.hasVerticalScroller = true; s.documentView = doc; return s
    }
    @objc private func showWindow() {
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil); window.makeFirstResponder(source)
    }
    @objc private func refresh() {
        let modes: [UInt32] = [2,0,1]
        guard modes.indices.contains(mode.selectedSegment), let converted = conversion(source.string, modes[mode.selectedSegment]) else {
            result.string = ""; feedback.stringValue = "ข้อมูลยาวเกิน 1 MB หรือไม่รองรับ"; return
        }
        result.string = converted
        feedback.stringValue = source.string.isEmpty ? "พร้อมใช้งาน" : (converted == source.string ? "ไม่พบคำที่ต้องแก้ในโหมดนี้" : "มีผลพร้อมให้ตรวจ")
    }
    func textDidChange(_ notification: Notification) { refresh() }
    @objc private func copyResult() {
        guard !result.string.isEmpty else { return }
        NSPasteboard.general.clearContents(); NSPasteboard.general.setString(result.string, forType: .string)
        feedback.stringValue = "คัดลอกแล้ว"
    }
    @objc private func clearText() { source.string = ""; result.string = ""; feedback.stringValue = "ล้างแล้ว" }
    @objc private func clearAndClose() { clearText(); window.close() }
    func windowWillClose(_ notification: Notification) { clearText() }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }

    // Services invoked by explicit selection in compatible apps. No synthetic
    // key events or global clipboard reads; only the pasteboard sent by Service.
    @objc func correctSelection(_ pasteboard: NSPasteboard, userData: String, error: AutoreleasingUnsafeMutablePointer<NSString?>) {
        guard let text = pasteboard.string(forType: .string), let value = UInt32(userData), value < 2,
              let converted = conversion(text, value) else {
            error.pointee = "SunDayType: no supported text selected"; return
        }
        pasteboard.clearContents()
        pasteboard.setString(converted, forType: .string)
    }
}

let application = NSApplication.shared
application.setActivationPolicy(.accessory)
let delegate = App()
application.delegate = delegate
application.run()
