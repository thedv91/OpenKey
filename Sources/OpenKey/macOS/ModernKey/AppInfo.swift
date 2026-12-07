//
//  AppInfo.swift
//  OpenKey
//

import SwiftUI

enum AppInfo {
    static let version = infoValue("CFBundleShortVersionString")
    static let versionDescription = "Phiên bản \(version) (build \(infoValue("CFBundleVersion"))) - Ngày cập nhật \(OpenKeyManager.getBuildDate() ?? "")"

    /// The index is the value saved in UserDefaults.
    static let inputTypes = ["Telex", "VNI", "Simple Telex 1", "Simple Telex 2"]
    static let codeTables = OpenKeyManager.getTableCodes() as? [String] ?? []

    private static func infoValue(_ key: String) -> String {
        Bundle.main.object(forInfoDictionaryKey: key) as? String ?? ""
    }
}

/// A picker whose selection is an index into `titles`.
struct IndexPicker: View {
    let titles: [String]
    @Binding var selection: Int

    var body: some View {
        Picker("", selection: $selection) {
            ForEach(titles.indices, id: \.self) { Text(titles[$0]) }
        }
        .labelsHidden()
    }
}

struct IconButton: View {
    let title: String
    let icon: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack {
                Image(nsImage: NSImage(named: icon) ?? NSImage())
                Text(title)
            }
            .frame(width: 110, height: 32)
        }
    }
}

struct WebLink: View {
    let address: String

    var body: some View {
        if let url = URL(string: address) {
            Link(address, destination: url)
        }
    }
}

struct CheckNewVersionButton: View {
    let appWindow: AppWindow
    @State private var isChecking = false

    var body: some View {
        Button(isChecking ? "Đang kiểm tra..." : "Kiểm tra bản mới...") {
            isChecking = true
            OpenKeyManager.checkNewVersion(appWindow.window) { isChecking = false }
        }
        .disabled(isChecking)
    }
}

struct AutoCapsMacroToggle: View {
    @EnvironmentObject private var settings: AppSettings

    var body: some View {
        Toggle("Tự động viết hoa theo phím tắt", isOn: settings.binding(.autoCapsMacro))
            .help("""
                VD: bạn định nghĩa "ko=không"
                Nếu bạn gõ: "ko" sẽ thành "không"
                Nếu bạn gõ "Ko" sẽ thành "Không"
                Nếu bạn gõ "KO" sẽ thành "KHÔNG"
                """)
    }
}
