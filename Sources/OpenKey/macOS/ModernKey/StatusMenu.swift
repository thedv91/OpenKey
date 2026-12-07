//
//  StatusMenu.swift
//  OpenKey
//

import AppKit

/// The menu bar icon and its menu. The menu actions are implemented by AppDelegate.
@objc final class StatusMenu: NSObject {
    private let statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
    private let inputMethodItem = StatusMenu.item("Bật Tiếng Việt", #selector(AppDelegate.onInputMethodSelected))
    private let quickConvertItem = StatusMenu.item("Chuyển mã nhanh", #selector(AppDelegate.onQuickConvert))

    //the tag of each item is the value saved in UserDefaults
    private let inputTypeItems = AppInfo.inputTypes.enumerated().map { index, title in
        StatusMenu.item(title, #selector(AppDelegate.onInputTypeSelected(_:)), tag: index)
    }
    private let codeItems = (["Unicode dựng sẵn"] + AppInfo.codeTables.dropFirst()).enumerated().map { index, title in
        StatusMenu.item(title, #selector(AppDelegate.onCodeSelected(_:)), tag: index)
    }

    override init() {
        super.init()
        statusItem.menu = StatusMenu.menu(
            [inputMethodItem, .separator(), StatusMenu.submenu("Kiểu gõ", inputTypeItems), .separator()]
            + codeItems.prefix(3)
            + [
                StatusMenu.submenu("Bảng mã khác", Array(codeItems.dropFirst(3))),
                .separator(),
                StatusMenu.item("Công cụ chuyển mã...", #selector(AppDelegate.onConvertTool)),
                quickConvertItem,
                .separator(),
                StatusMenu.item("Bảng điều khiển...", #selector(AppDelegate.onControlPanelSelected)),
                StatusMenu.item("Gõ tắt...", #selector(AppDelegate.onMacroSelected)),
                StatusMenu.item("Giới thiệu", #selector(AppDelegate.onAboutSelected)),
                .separator(),
                StatusMenu.item("Thoát", #selector(NSApplication.terminate(_:)), keyEquivalent: "q"),
            ])
    }

    /// Shows the typing mode, input type and code table saved in UserDefaults.
    @objc func refresh() {
        let defaults = UserDefaults.standard
        let isVietnamese = defaults.integer(forKey: "InputMethod") == 1
        let inputType = defaults.integer(forKey: "InputType")
        let codeTable = defaults.integer(forKey: "CodeTable")

        inputMethodItem.state = isVietnamese ? .on : .off
        inputTypeItems.forEach { $0.state = $0.tag == inputType ? .on : .off }
        codeItems.forEach { $0.state = $0.tag == codeTable ? .on : .off }

        //the menu item shows the saved mode, the icon shows what typing in the front app does
        let isTypingVietnamese = isVietnamese && !IsFrontAppAlwaysEnglish()
        let icon = NSImage(named: isTypingVietnamese ? "Status" : "StatusEng")
        icon?.isTemplate = defaults.integer(forKey: "GrayIcon") != 0
        statusItem.button?.image = icon
        statusItem.button?.alternateImage = NSImage(named: isTypingVietnamese ? "StatusHighlighted" : "StatusHighlightedEng")
    }

    @objc func refreshQuickConvertHotKey() {
        if let hotKey = HotKey(status: convertToolHotKey).menuTitle {
            quickConvertItem.title = "Chuyển mã nhanh - [\(hotKey)]"
        } else {
            quickConvertItem.title = "Chuyển mã nhanh"
        }
    }

    private static func item(_ title: String, _ action: Selector, tag: Int = 0, keyEquivalent: String = "") -> NSMenuItem {
        let item = NSMenuItem(title: title, action: action, keyEquivalent: keyEquivalent)
        item.tag = tag
        return item
    }

    private static func submenu(_ title: String, _ items: [NSMenuItem]) -> NSMenuItem {
        let item = NSMenuItem(title: title, action: nil, keyEquivalent: "")
        item.submenu = menu(items)
        return item
    }

    private static func menu(_ items: [NSMenuItem]) -> NSMenu {
        let menu = NSMenu()
        menu.autoenablesItems = false
        menu.items = items
        return menu
    }
}
