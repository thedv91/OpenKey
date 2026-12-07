//
//  HotKey.swift
//  OpenKey
//

import Carbon.HIToolbox
import SwiftUI

/// A hot key in the format the engine and UserDefaults use:
/// key code in bits 0-7, modifiers in bits 8-11, beep in bit 15, the key's character in bits 24-31.
struct HotKey {
    enum Flag: Int32 {
        case control = 0x100
        case option = 0x200
        case command = 0x400
        case shift = 0x800
        case beep = 0x8000
    }

    /// Stands for "modifiers only", both as key code and as character.
    static let noKey: UInt8 = 0xFE

    var status: Int32

    subscript(flag: Flag) -> Bool {
        get { status & flag.rawValue != 0 }
        set { status = newValue ? status | flag.rawValue : status & ~flag.rawValue }
    }

    var character: UInt8 {
        UInt8(truncatingIfNeeded: status >> 24)
    }

    mutating func setKey(code: UInt8, character: UInt8) {
        let flags = UInt32(bitPattern: status) & 0x00FF_FF00
        status = Int32(bitPattern: flags | UInt32(code) | UInt32(character) << 24)
    }

    /// Space is stored with its key code in place of its character.
    var keyLabel: String {
        switch Int(character) {
        case kVK_Space: return "Space"
        case Int(HotKey.noKey): return ""
        default: return String(format: "%c", Int32(character))
        }
    }

    /// For example "⌃ + ⌥ + Z"; nil without a modifier.
    var menuTitle: String? {
        let modifiers: [(Flag, String)] = [(.control, "⌃"), (.option, "⌥"), (.command, "⌘"), (.shift, "⇧")]
        var parts = modifiers.filter { self[$0.0] }.map { $0.1 }
        guard !parts.isEmpty else { return nil }
        if character != HotKey.noKey {
            parts.append(Int(character) == kVK_Space ? "␣ " : keyLabel)
        }
        return parts.joined(separator: " + ").uppercased()
    }
}

struct HotKeyEditor: View {
    @Binding var hotKey: HotKey

    var body: some View {
        HStack(spacing: 18) {
            Toggle("⌃", isOn: $hotKey[.control]).help("Phím Control")
            Toggle("⌥", isOn: $hotKey[.option]).help("Phím Option")
            Toggle("⌘", isOn: $hotKey[.command]).help("Phím Command")
            Toggle("⇧", isOn: $hotKey[.shift]).help("Phím Shift")
            HotKeyField(hotKey: $hotKey)
                .frame(width: 60, height: 24)
                .help("Nhập ký tự vào đây")
        }
        .fixedSize()
    }
}

/// A text field that holds the single key pressed in it.
private struct HotKeyField: NSViewRepresentable {
    @Binding var hotKey: HotKey

    func makeNSView(context: Context) -> HotKeyTextField {
        let field = HotKeyTextField()
        field.alignment = .center
        (field.cell as? NSTextFieldCell)?.allowedInputSourceLocales = [NSAllRomanInputSourcesLocaleIdentifier]
        return field
    }

    func updateNSView(_ field: HotKeyTextField, context: Context) {
        field.onKeyChange = { code, character in
            hotKey.setKey(code: code, character: character)
            return hotKey.keyLabel
        }
        if field.stringValue != hotKey.keyLabel {
            field.stringValue = hotKey.keyLabel
        }
    }
}

private final class HotKeyTextField: NSTextField {
    /// Saves the pressed key and returns the text to show for it.
    var onKeyChange: ((_ code: UInt8, _ character: UInt8) -> String)?

    private var eventMonitor: Any?
    private var lastKeyCode: UInt16 = 0
    private var lastCharacter: UInt8 = 0

    deinit {
        stopMonitoring()
    }

    override func becomeFirstResponder() -> Bool {
        let accepted = super.becomeFirstResponder()
        if accepted && eventMonitor == nil {
            eventMonitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
                self?.lastKeyCode = event.keyCode
                self?.lastCharacter = event.characters?.utf8.first ?? 0
                return event
            }
        }
        return accepted
    }

    override func textDidChange(_ notification: Notification) {
        guard let onKeyChange else { return }
        switch Int(lastKeyCode) {
        case kVK_Space:
            stringValue = onKeyChange(UInt8(kVK_Space), UInt8(kVK_Space))
        case kVK_Delete, kVK_ForwardDelete:
            stringValue = onKeyChange(HotKey.noKey, HotKey.noKey)
        default:
            stringValue = onKeyChange(UInt8(truncatingIfNeeded: lastKeyCode), lastCharacter)
        }
    }

    override func textDidEndEditing(_ notification: Notification) {
        stopMonitoring()
        super.textDidEndEditing(notification)
    }

    private func stopMonitoring() {
        if let eventMonitor {
            NSEvent.removeMonitor(eventMonitor)
        }
        eventMonitor = nil
    }
}
