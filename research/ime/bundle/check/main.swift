import Foundation
import Darwin

// Separate checker executable: it never imports InputMethodKit or launches a
// server. All marker tests use a disposable, synthetic temporary home.
var pass = 0, fail = 0
func check(_ predicate: @autoclosure () -> Bool, _ name: String) {
    if predicate() { pass += 1; print("PASS \(name)") } else { fail += 1; print("FAIL \(name)") }
}
let root = FileManager.default.temporaryDirectory.appendingPathComponent("sundaytype-arm-fixture-\(UUID().uuidString)",isDirectory:true)
try FileManager.default.createDirectory(at: root, withIntermediateDirectories:true)
defer { try? FileManager.default.removeItem(at:root) }
let canonicalHome = root.resolvingSymlinksInPath()
let app = PilotGate.expectedApp(home:canonicalHome)
let marker = PilotGate.markerURL(home:canonicalHome)
try FileManager.default.createDirectory(at:app,withIntermediateDirectories:true)
try FileManager.default.createDirectory(at:marker.deletingLastPathComponent(),withIntermediateDirectories:true)
let uid = geteuid()
func write(_ bytes:[UInt8], _ mode:mode_t = 0o600) throws {
    try? FileManager.default.removeItem(at:marker)
    try Data(bytes).write(to:marker)
    guard chmod(marker.path,mode) == 0 else { throw NSError(domain:"test fixture chmod", code:1) }
}
check(PilotGate.isExactInstalledLocation(app:app,home:canonicalHome),"exact synthetic account location")
check(!PilotGate.isExactInstalledLocation(app:canonicalHome.appendingPathComponent(PilotGate.applicationName),home:canonicalHome),"deny detached build path")
check(!PilotGate.isExactInstalledLocation(app:app.deletingLastPathComponent().appendingPathComponent("Different.app"),home:canonicalHome),"deny wrong app name")
let redirected = canonicalHome.appendingPathComponent("Redirected.app",isDirectory:true)
try FileManager.default.createDirectory(at:redirected,withIntermediateDirectories:true)
try FileManager.default.removeItem(at:app)
try FileManager.default.createSymbolicLink(at:app,withDestinationURL:redirected)
check(!PilotGate.isExactInstalledLocation(app:app,home:canonicalHome),"deny symlinked installed path")
try FileManager.default.removeItem(at:app)
try FileManager.default.createDirectory(at:app,withIntermediateDirectories:true)
check(!PilotGate.markerIsValid(file:marker,expectedUID:uid),"deny missing marker")
try write(PilotGate.markerBytes)
check(PilotGate.markerIsValid(file:marker,expectedUID:uid),"admit exact owner-only marker")
check(!PilotGate.markerIsValid(file:marker,expectedUID:uid &+ 1),"deny wrong owner")
check(!PilotGate.markerIsValid(file:marker,expectedUID:0),"deny root")
try write(PilotGate.markerBytes,0o644)
check(!PilotGate.markerIsValid(file:marker,expectedUID:uid),"deny public-readable marker")
check(!PilotGate.ownerOnlyRegularMode(mode_t(S_IFREG) | 0o4600),"deny synthetic setuid mode bits")
try write(PilotGate.markerBytes+[0])
check(!PilotGate.markerIsValid(file:marker,expectedUID:uid),"deny extra bytes")
try write(Array(repeating:UInt8(65),count:PilotGate.markerBytes.count))
check(!PilotGate.markerIsValid(file:marker,expectedUID:uid),"deny wrong content same length")
try write(PilotGate.markerBytes)
let alias = canonicalHome.appendingPathComponent("marker-alias")
try FileManager.default.createSymbolicLink(at:alias,withDestinationURL:marker)
check(!PilotGate.markerIsValid(file:alias,expectedUID:uid),"deny symlink")
let hard = canonicalHome.appendingPathComponent("marker-hardlink")
try FileManager.default.linkItem(at:marker,to:hard)
check(!PilotGate.markerIsValid(file:marker,expectedUID:uid),"deny shared hardlink")
try FileManager.default.removeItem(at:hard)
try FileManager.default.removeItem(at:marker)
check(!PilotGate.markerIsValid(file:marker,expectedUID:uid),"revocation by removal")
try FileManager.default.createDirectory(at:marker,withIntermediateDirectories:false)
check(!PilotGate.markerIsValid(file:marker,expectedUID:uid),"deny directory")
try FileManager.default.removeItem(at:marker)
guard mkfifo(marker.path,0o600) == 0 else { exit(1) }
check(!PilotGate.markerIsValid(file:marker,expectedUID:uid),"deny FIFO without blocking")
try FileManager.default.removeItem(at:marker)
check(!PilotGate.currentBundleArmed(),"synthetic checker is not armed server")
let built = URL(fileURLWithPath:CommandLine.arguments[1],isDirectory:true)
let infoURL = built.appendingPathComponent("Contents/Info.plist")
let data = try Data(contentsOf:infoURL)
let info = try PropertyListSerialization.propertyList(from:data,format:nil) as? [String:Any] ?? [:]
check(PilotGate.metadataMatches(info),"exact public SDK IMK bundle metadata")
var wrong = info; wrong["InputMethodServerControllerClass"] = "WrongController"
check(!PilotGate.metadataMatches(wrong),"deny mismatched controller class")
wrong = info; wrong["CFBundleIdentifier"] = "com.aase7en.sundaytype"
check(!PilotGate.metadataMatches(wrong),"distinct v0.1 identity")
let iconURL=built.appendingPathComponent("Contents/Resources/\(PilotGate.iconName)")
let iconMagic = try? Data(contentsOf:iconURL).prefix(4)
check(iconMagic == Data([0x49,0x49,0x2a,0]) || iconMagic == Data([0x4d,0x4d,0,0x2a]),"real TIFF input icon")
check(FileManager.default.isExecutableFile(atPath:built.appendingPathComponent("Contents/MacOS/SunDayTypePilot").path),"bundle executable exists")
check(!PilotGate.isExactInstalledLocation(app:built,home:canonicalHome),"built artifact is not installed or armed")
check(info["SMPrivilegedExecutables"] == nil && info["NSServices"] == nil && info["NSAppleEventsUsageDescription"] == nil,"no privileged services or automation declarations")
print("SunDayType packaging and arming checks: \(pass)/\(pass+fail)")
exit(fail == 0 ? 0 : 1)
