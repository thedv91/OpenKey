//
//  ConvertToolView.swift
//  OpenKey
//

import SwiftUI

struct ConvertToolView: View {
    @EnvironmentObject private var settings: AppSettings

    var body: some View {
        VStack(spacing: 14) {
            GroupBox("Tùy chọn chung") {
                HStack(alignment: .top) {
                    VStack(alignment: .leading, spacing: 10) {
                        Toggle("Chuyển sang chữ HOA", isOn: settings.letterCaseBinding(.convertToAllCaps))
                        Toggle("Chuyển sang chữ thường", isOn: settings.letterCaseBinding(.convertToAllNonCaps))
                        Toggle("Loại bỏ dấu câu", isOn: settings.binding(.convertRemoveMark))
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    VStack(alignment: .leading, spacing: 10) {
                        Toggle("Đặt chữ Hoa đầu câu", isOn: settings.letterCaseBinding(.convertToCapsFirstLetter))
                        Toggle("Đặt chữ Hoa Sau Mỗi Từ", isOn: settings.letterCaseBinding(.convertToCapsEachWord))
                        Toggle("Thông báo khi chuyển xong", isOn: settings.binding(.convertAlert))
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .padding(8)
            }
            GroupBox("Lựa chọn") {
                VStack(alignment: .leading, spacing: 12) {
                    Toggle("Chuyển mã trong Clipboard", isOn: .constant(true))
                        .disabled(true)
                    HStack(alignment: .bottom) {
                        VStack(alignment: .leading) {
                            Text("Bảng mã nguồn")
                            IndexPicker(titles: AppInfo.codeTables, selection: $settings.convertFromCode)
                        }
                        Button("⇄") { settings.swapConvertCodes() }
                        VStack(alignment: .trailing) {
                            Text("Bảng mã đích")
                            IndexPicker(titles: AppInfo.codeTables, selection: $settings.convertToCode)
                        }
                    }
                    HStack(spacing: 18) {
                        Text("Phím chuyển mã nhanh:")
                        HotKeyEditor(hotKey: $settings.convertHotKey)
                    }
                }
                .padding(8)
            }
            HStack(spacing: 30) {
                IconButton(title: "Chuyển mã", icon: "StartConvert", action: convertClipboard)
                IconButton(title: "Đóng", icon: "OK") { AppWindow.convertTool.close() }
            }
        }
        .padding(20)
        .frame(width: 520)
        .fixedSize()
    }

    private func convertClipboard() {
        let window = AppWindow.convertTool.window
        if !OpenKeyManager.quickConvert() {
            OpenKeyManager.showMessage(window, message: "Không có dữ liệu trong clipboard!", subMsg: "Hãy sao chép một đoạn text để chuyển đổi!")
        } else if settings.isOn(.convertAlert) {
            OpenKeyManager.showMessage(window, message: "Chuyển mã thành công!", subMsg: "Kết quả đã được lưu trong clipboard.")
        }
    }
}
