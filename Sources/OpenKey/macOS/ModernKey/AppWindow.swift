//
//  AppWindow.swift
//  OpenKey
//

import SwiftUI

/// One of the app's windows. It is created the first time it is shown and kept after it is closed.
@objc final class AppWindow: NSObject {
    @objc static let controlPanel = AppWindow(title: "OpenKeyNext \(AppInfo.version) - Bộ gõ Tiếng Việt") { ControlPanelView() }
    @objc static let macro = AppWindow(title: "Thiết lập gõ tắt", styleMask: [.titled, .closable, .miniaturizable, .resizable]) { MacroView() }
    @objc static let convertTool = AppWindow(title: "Công cụ chuyển mã") { ConvertToolView() }
    @objc static let about = AppWindow(title: "Giới thiệu") { AboutView() }

    private let makeWindow: () -> NSWindow
    @objc private(set) lazy var window = makeWindow()

    private init<Content: View>(title: String, styleMask: NSWindow.StyleMask = [.titled, .closable], content: @escaping () -> Content) {
        makeWindow = {
            let controller = NSHostingController(rootView: content().environmentObject(AppSettings.shared))
            let window = NSWindow(contentViewController: controller)
            window.title = title
            window.styleMask = styleMask
            window.isReleasedWhenClosed = false
            //center() needs the final size, which the window otherwise gets only once it is on screen
            window.setContentSize(controller.sizeThatFits(in: NSSize(width: 600, height: 480)))
            window.center()
            return window
        }
    }

    @objc func show() {
        if window.isVisible {
            return
        }
        window.makeKeyAndOrderFront(nil)
        window.level = .floating
    }

    func close() {
        window.close()
    }
}
