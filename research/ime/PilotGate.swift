import Foundation
import Darwin

// An explicit arming gate for a separately supervised synthetic test account.
// It does not create the file, install, register, choose a source or persist UI
// state. The marker contains only a non-secret fixed consent phrase. Every
// controller write rechecks this small file, so removing it disables mutations.
enum PilotGate {
    static let applicationName = "SunDayTypePilot.app"
    static let bundleID = "com.aase7en.inputmethod.SunDayTypePilot"
    static let connectionName = "com.aase7en.inputmethod.SunDayTypePilot_Connection"
    static let controllerName = "SunDayTypePilotController"
    static let iconName = "SunDayTypePilot.tif"
    static let markerName = "SYNTHETIC-TEXTEDIT-ONLY.arm"
    static let markerBytes = Array("SUN DAY TYPE SYNTHETIC TEXTEDIT PILOT\n".utf8)

    static func expectedApp(home: URL) -> URL {
        home.standardizedFileURL.resolvingSymlinksInPath()
            .appendingPathComponent("Library/Input Methods", isDirectory: true)
            .appendingPathComponent(applicationName, isDirectory: true)
    }
    static func markerURL(home: URL) -> URL {
        home.standardizedFileURL.resolvingSymlinksInPath()
            .appendingPathComponent("Library/Application Support/SunDayTypePilot", isDirectory: true)
            .appendingPathComponent(markerName, isDirectory: false)
    }
    static func isExactInstalledLocation(app: URL, home: URL) -> Bool {
        let expected = expectedApp(home: home).path
        return app.isFileURL && app.standardizedFileURL.path == expected &&
            app.resolvingSymlinksInPath().path == expected
    }
    static func ownerOnlyRegularMode(_ mode: mode_t) -> Bool {
        (mode & mode_t(S_IFMT)) == mode_t(S_IFREG) && (mode & 0o7777) == 0o600
    }
    static func markerIsValid(file: URL, expectedUID: uid_t) -> Bool {
        guard expectedUID != 0, file.isFileURL,
              file.standardizedFileURL.path == file.resolvingSymlinksInPath().path else { return false }
        // Refuse symlink/FIFO/directory and avoid blocking on unusual files.
        let fd = file.path.withCString { open($0, O_RDONLY | O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC) }
        guard fd >= 0 else { return false }
        defer { _ = Darwin.close(fd) }
        var metadata = stat()
        guard fstat(fd, &metadata) == 0,
              ownerOnlyRegularMode(metadata.st_mode),
              metadata.st_uid == expectedUID,
              metadata.st_nlink == 1,
              metadata.st_size == off_t(markerBytes.count) else { return false }
        var bytes = [UInt8](repeating: 0, count: markerBytes.count)
        let readCount = bytes.withUnsafeMutableBytes { Darwin.read(fd, $0.baseAddress, $0.count) }
        guard readCount == markerBytes.count, bytes == markerBytes else { return false }
        var extra: UInt8 = 0
        return Darwin.read(fd, &extra, 1) == 0
    }
    static func currentBundleArmed() -> Bool {
        let home = FileManager.default.homeDirectoryForCurrentUser
        return Bundle.main.bundleIdentifier == bundleID &&
            isExactInstalledLocation(app: Bundle.main.bundleURL, home: home) &&
            markerIsValid(file: markerURL(home: home), expectedUID: geteuid())
    }

    static func metadataMatches(_ info: [String:Any]) -> Bool {
        info["CFBundleIdentifier"] as? String == bundleID &&
        info["TISInputSourceID"] as? String == bundleID &&
        info["CFBundleExecutable"] as? String == "SunDayTypePilot" &&
        info["CFBundlePackageType"] as? String == "APPL" &&
        info["LSBackgroundOnly"] as? Bool == true &&
        info["InputMethodConnectionName"] as? String == connectionName &&
        info["InputMethodServerControllerClass"] as? String == controllerName &&
        info["tsInputMethodIconFileKey"] as? String == iconName &&
        info["tsInputMethodCharacterRepertoireKey"] as? [String] == ["en","th"] &&
        info["TISIntendedLanguage"] as? String == "th" &&
        info["LSMinimumSystemVersion"] as? String == "13.0"
    }
}
