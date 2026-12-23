import Cocoa
import InputMethodKit

// The build/check scripts NEVER execute this program. This is an opt-in pilot
// entrypoint, not an installer. No TIS registration or source selection code.
// Outside the exact test-account path, or without the exact owner-only arming
// marker, exit *before* allocating NSApplication or IMKServer.
guard let info = Bundle.main.infoDictionary, PilotGate.metadataMatches(info),
      PilotGate.currentBundleArmed() else { exit(78) }
// Ensure the class named in Info.plist exists, without instantiating it.
guard NSClassFromString(PilotGate.controllerName) == PilotController.self else { exit(78) }
let application = NSApplication.shared
guard let server = IMKServer(name: PilotGate.connectionName, bundleIdentifier: PilotGate.bundleID) else { exit(78) }
withExtendedLifetime(server) { application.run() }
