//
//  AppRulesView.swift
//  OpenKey
//

import SwiftUI
import UniformTypeIdentifiers

/// The control panel tab with the settings that apply to single apps.
struct AppRulesView: View {
    private struct App: Identifiable {
        let id: String
        let name: String
        private let path: String?

        var icon: NSImage {
            path.map(NSWorkspace.shared.icon(forFile:)) ?? NSWorkspace.shared.icon(for: .applicationBundle)
        }

        init(bundleID: String) {
            id = bundleID
            path = NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleID)?.path
            if let path {
                //Finder can be set to show all filename extensions
                name = FileManager.default.displayName(atPath: path).replacingOccurrences(of: ".app", with: "", options: [.anchored, .backwards])
            } else {
                name = bundleID
            }
        }
    }

    @EnvironmentObject private var settings: AppSettings

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Table(listedApps) {
                TableColumn("Ứng dụng") { app in
                    HStack {
                        Image(nsImage: app.icon).resizable().frame(width: 16, height: 16)
                        Text(app.name)
                    }
                }
                TableColumn("Luôn gõ tiếng Anh") { app in
                    ruleToggle("Luôn gõ tiếng Anh", APP_RULE_ALWAYS_ENGLISH, app)
                }
                .width(120)
                TableColumn("Gửi từng phím") { app in
                    ruleToggle("Gửi từng phím", APP_RULE_SEND_KEY_STEP_BY_STEP, app)
                }
                .width(100)
                TableColumn("") { app in
                    Button { settings.appRules[app.id] = nil } label: {
                        Label("Xoá", systemImage: "minus.circle").labelStyle(.iconOnly)
                    }
                    .buttonStyle(.borderless)
                }
                .width(24)
            }
            HStack {
                Menu("Thêm ứng dụng") {
                    ForEach(runningApps) { app in
                        Button(app.name) { add(app.id) }
                    }
                    Divider()
                    Button("Chọn ứng dụng khác...", action: chooseApp)
                }
                .fixedSize()
                Text("\"Gửi từng phím\" dành cho ứng dụng hiện sai chữ khi gõ tiếng Việt.")
                    .font(.callout)
                    .foregroundStyle(.secondary)
            }
        }
        .padding(16)
    }

    private var listedApps: [App] {
        sortedByName(settings.appRules.keys.map(App.init))
    }

    private var runningApps: [App] {
        let bundleIDs = NSWorkspace.shared.runningApplications
            .filter { $0.activationPolicy == .regular }
            .compactMap(\.bundleIdentifier)
        return sortedByName(Set(bundleIDs)
            .subtracting(settings.appRules.keys)
            .subtracting([OPENKEY_BUNDLE])
            .map(App.init))
    }

    private func sortedByName(_ apps: [App]) -> [App] {
        apps.sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
    }

    private func ruleToggle(_ title: String, _ rule: Int32, _ app: App) -> some View {
        Toggle(title, isOn: settings.appRuleBinding(rule, for: app.id)).labelsHidden()
    }

    private func add(_ bundleID: String) {
        if settings.appRules[bundleID] == nil {
            settings.appRules[bundleID] = Int(APP_RULE_ALWAYS_ENGLISH)
        }
    }

    private func chooseApp() {
        let panel = NSOpenPanel()
        panel.message = "Chọn ứng dụng"
        panel.directoryURL = URL(fileURLWithPath: "/Applications")
        panel.allowedContentTypes = [.applicationBundle]
        panel.level = .statusBar
        if panel.runModal() == .OK, let url = panel.url, let bundleID = Bundle(url: url)?.bundleIdentifier {
            add(bundleID)
        }
    }
}
