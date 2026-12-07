//
//  MacroView.swift
//  OpenKey
//

import SwiftUI
import UniformTypeIdentifiers

struct MacroView: View {
    private struct Row: Identifiable {
        let id: Int
        let text: String
        let content: String
    }

    @State private var rows: [Row] = []
    @State private var selection: Row.ID?
    @State private var text = ""
    @State private var content = ""
    @FocusState private var isTextFocused: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(alignment: .bottom) {
                VStack(alignment: .leading) {
                    Text("Từ gõ tắt")
                    TextField("", text: $text)
                        .focused($isTextFocused)
                }
                .frame(width: 110)
                VStack(alignment: .leading) {
                    Text("Nội dung đầy đủ")
                    TextField("", text: $content)
                }
                Button(action: addMacro) {
                    Label(MacroTable.contains(text) ? "Sửa" : "Thêm", systemImage: "plus")
                }
                Button(action: deleteMacro) {
                    Label("Xoá", systemImage: "minus")
                }
            }
            Text("Nội dung có thể chứa {date} (ngày), {time} (giờ), và kết thúc bằng {clipboard} để dán clipboard.")
                .font(.callout)
                .foregroundStyle(.secondary)
            Table(rows, selection: $selection) {
                TableColumn("Từ gõ tắt", value: \.text).width(min: 40, ideal: 100, max: 160)
                TableColumn("Nội dung đầy đủ", value: \.content)
            }
            HStack {
                AutoCapsMacroToggle()
                Spacer()
                Button("Nạp từ file...", action: importFile)
                Button("Xuất ra file...", action: exportFile)
            }
        }
        .padding(20)
        .frame(minWidth: 560, idealWidth: 600, minHeight: 320, idealHeight: 480)
        .onAppear(perform: reload)
        .onChange(of: selection) { selected in
            if let row = rows.first(where: { $0.id == selected }) {
                text = row.text
                content = row.content
            }
        }
    }

    private func reload() {
        selection = nil
        rows = MacroTable.allEntries().enumerated().map { Row(id: $0.offset, text: $0.element.text, content: $0.element.content) }
    }

    private func clearFields() {
        text = ""
        content = ""
        isTextFocused = true
    }

    private func addMacro() {
        if text.isEmpty || content.isEmpty {
            showMessage("Bạn hãy nhập từ cần gõ tắt!")
            return
        }
        MacroTable.add(text, content: content)
        clearFields()
        reload()
    }

    private func deleteMacro() {
        if text.isEmpty {
            showMessage("Bạn hãy chọn từ cần xoá!")
            return
        }
        if MacroTable.remove(text) {
            clearFields()
            reload()
        }
    }

    private func importFile() {
        let panel = NSOpenPanel()
        panel.message = "Chọn file dữ liệu gõ tắt"
        panel.allowedContentTypes = [.plainText]
        panel.level = .statusBar
        guard panel.runModal() == .OK, let url = panel.url else { return }

        let alert = makeAlert("Bạn có muốn giữ lại các dữ liệu hiện tại không?")
        alert.addButton(withTitle: "Có")
        alert.addButton(withTitle: "Không")
        alert.beginSheetModal(for: AppWindow.macro.window) { response in
            MacroTable.importFile(url.path, keepingExisting: response == .alertFirstButtonReturn)
            reload()
        }
    }

    private func exportFile() {
        let panel = NSSavePanel()
        panel.canCreateDirectories = true
        panel.title = "Chọn nơi lưu dữ liệu gõ tắt"
        panel.message = "Chọn nơi lưu dữ liệu gõ tắt"
        panel.allowedContentTypes = [.plainText]
        panel.isExtensionHidden = false
        panel.nameFieldStringValue = "OpenKeyNextMacro"
        if panel.runModal() == .OK, let url = panel.url {
            MacroTable.exportFile(url.path)
        }
    }

    private func showMessage(_ message: String) {
        let alert = makeAlert(message)
        alert.addButton(withTitle: "OK")
        alert.beginSheetModal(for: AppWindow.macro.window)
    }

    private func makeAlert(_ message: String) -> NSAlert {
        let alert = NSAlert()
        alert.messageText = "Gõ tắt"
        alert.informativeText = message
        alert.alertStyle = .critical
        return alert
    }
}
