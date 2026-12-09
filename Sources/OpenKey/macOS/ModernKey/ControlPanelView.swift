//
//  ControlPanelView.swift
//  OpenKey
//

import SwiftUI

struct ControlPanelView: View {
    @EnvironmentObject private var settings: AppSettings
    private let canImportOriginalSettings = OriginalOpenKey.hasSettings

    var body: some View {
        VStack(spacing: 14) {
            GroupBox("Điều khiển") {
                typingControls.padding(8)
            }
            TabView {
                typingTab.tabItem { Text("Bộ gõ") }
                macroTab.tabItem { Text("Gõ tắt") }
                AppRulesView().tabItem { Text("Ứng dụng") }
                systemTab.tabItem { Text("Hệ thống") }
                infoTab.tabItem { Text("Thông tin") }
            }
            .frame(height: 312)
            HStack(spacing: 30) {
                IconButton(title: "Kết thúc", icon: "ExitButton") { NSApp.terminate(nil) }
                IconButton(title: "Mặc định", icon: "ThumbUp", action: confirmDefaultConfig)
                IconButton(title: "OK", icon: "OK") { AppWindow.controlPanel.close() }
            }
        }
        .padding(20)
        .frame(width: 640)
        .fixedSize()
    }

    private var typingControls: some View {
        Grid(alignment: .leading, horizontalSpacing: 12, verticalSpacing: 12) {
            GridRow {
                Text("Kiểu gõ:")
                HStack {
                    IndexPicker(titles: AppInfo.inputTypes, selection: $settings.inputType)
                        .help("Lựa chọn kiểu gõ của bạn")
                    Text("Bảng mã:").padding(.leading, 12)
                    IndexPicker(titles: AppInfo.codeTables, selection: $settings.codeTable)
                        .help("Chọn bảng mã cần gõ, thường là Unicode")
                }
            }
            GridRow {
                Text("Phím chuyển:")
                HStack(spacing: 18) {
                    HotKeyEditor(hotKey: $settings.switchHotKey)
                    Toggle("Kêu beep", isOn: $settings.switchHotKey[.beep])
                        .help("Kêu tiếng beep mỗi khi chuyển chế độ, không có tác dụng với tính năng chuyển chế độ thông minh")
                }
                .fixedSize()
            }
            GridRow {
                Text("Chế độ gõ:")
                Picker("", selection: $settings.isVietnamese) {
                    Text("Tiếng Việt").tag(true)
                    Text("English").tag(false)
                }
                .pickerStyle(.radioGroup)
                .horizontalRadioGroupLayout()
                .labelsHidden()
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var typingTab: some View {
        TwoColumns {
            Toggle("Đặt dấu oà, uý (thay vì òa, úy)", isOn: settings.binding(.modernOrthography))
                .help("Đặt dấu kiểu cũ và kiểu mới")
            Toggle("Sửa lỗi gợi ý (trình duyệt, Excel,...)", isOn: settings.binding(.fixRecommendBrowser))
                .help("Sửa lỗi đúp từ trên thanh địa chỉ trình duyệt, Excel,...")
            Toggle("Viết Hoa chữ cái đầu câu", isOn: settings.binding(.upperCaseFirstChar))
                .help("Tự động viết hoa sau dấu chấm ngắt câu và sau khi xuống dòng")
            Toggle("Chuyển chế độ thông minh", isOn: settings.binding(.smartSwitchKey))
                .help("Bạn đang sử dụng Safari và dùng chế độ gõ Tiếng Việt, bạn chuyển qua Terminal và chuyển chế độ gõ qua Tiếng Anh, OpenKeyNext sẽ tự ghi nhớ thao tác cho bạn, khi bạn chuyển về lại Safari, OpenKeyNext sẽ tự chuyển sang chế độ Tiếng Việt, sau đó nếu lại quay lại Terminal, OpenKeyNext cũng sẽ tự đổi qua chế độ Tiếng Anh")
            Toggle("Tự ghi nhớ bảng mã theo ứng dụng", isOn: settings.binding(.rememberCode))
                .help("OpenKeyNext sẽ tự động ghi nhớ bạn đã dùng bảng mã nào cho ứng dụng nào, để lần sau khi chuyển qua ứng dụng đó, OpenKeyNext sẽ tự động chuyển sang bảng mã đó cho bạn. Rất thích hợp cho các ứng dụng kỹ thuật như Photoshop, CAD,...")
            Toggle("Tự khôi phục từ tiếng Anh", isOn: settings.binding(.restoreEnglishWord))
                .help("Khi gõ xong một từ tiếng Anh mà chữ hiện ra không phải tiếng Việt, OpenKeyNext trả lại các phím đã gõ.\nVí dụ: dât→data, ỏigin→origin. Từ trùng với chữ Việt thông dụng như been→bên thì giữ nguyên.\nTừ trùng với chữ Việt hiếm gặp như is→í thì ra tiếng Anh, bấm Backspace hai lần để lấy lại chữ Việt")
            Toggle("Tự chuyển Anh/Việt khi gõ", isOn: settings.binding(.autoSwitchLanguage))
                .help("Đang ở chế độ tiếng Anh mà gõ một từ tiếng Việt thì OpenKeyNext sửa từ đó cùng các từ tiếng Việt liền trước và chuyển sang tiếng Việt, ví dụ truowngf→trường. Bấm Backspace hai lần để lấy lại những gì đã gõ và chế độ tiếng Anh.\nĐang ở chế độ tiếng Việt thì gõ ba từ tiếng Anh liền nhau mới chuyển.\nCần bật \"Tự khôi phục từ tiếng Anh\". Không dùng với kiểu gõ VNI và ứng dụng luôn gõ tiếng Anh")
                .disabled(!settings.isOn(.restoreEnglishWord) || settings.inputType == AppInfo.inputTypes.firstIndex(of: "VNI"))
        } trailing: {
            Toggle("Kiểm tra chính tả", isOn: settings.binding(.checkSpelling))
                .help("Tính năng kiểm tra chính tả tương đối, hạn chế gõ sai từ")
            Group {
                Toggle("Tự khôi phục phím với từ sai", isOn: settings.binding(.restoreIfInvalidWord))
                    .help("Từ nào gõ sai với Tiếng Việt thì tự động khôi phục các phím đã gõ")
                Toggle("Cho phép \"z w j f\" làm phụ âm", isOn: settings.binding(.allowConsonantZFWJ))
                    .help("Vẫn cho phép gõ các chữ z w j f làm phụ âm đầu khi bật tính năng kiểm tra chính tả")
                Toggle("Tạm tắt chính tả bằng phím ⌃", isOn: settings.binding(.tempOffSpelling))
                    .help("Tạm tắt kiểm tra chính tả khi gõ một từ nào đó như từ Đắk Lắk, Krông,... Kiểm tra chính tả sẽ phục hồi trở lại cho từ tiếp theo")
            }
            .disabled(!settings.isOn(.checkSpelling))
            Toggle("Tạm tắt OpenKeyNext bằng phím ⌘", isOn: settings.binding(.tempOffOpenKey))
                .help("Bằng cách bấm phím Command, OpenKeyNext sẽ tạm ngừng hoạt động cho tới khi bạn gõ 1 từ mới.")
            Toggle("Khôi phục phím đã gõ bằng phím Esc", isOn: settings.binding(.restoreOnEsc))
                .help("Bấm Esc khi đang gõ dở một từ để lấy lại đúng các phím đã gõ, ví dụ ỏigin→origin. Lần bấm này ứng dụng không nhận được phím Esc, nên người dùng Vim phải bấm thêm lần nữa")
        } footer: {
            Toggle("Tắt tiếng Việt khi bộ gõ hệ thống khác tiếng Anh", isOn: settings.binding(.otherLanguage))
                .help("OpenKeyNext sẽ tự động tắt gõ tiếng Việt khi bộ gõ hệ thống không phải là tiếng Anh.")
        }
    }

    private var macroTab: some View {
        TwoColumns {
            Toggle("Cho phép gõ tắt", isOn: settings.binding(.useMacro))
                .help("Bật chế độ gõ tắt để tiết kiệm thời gian gõ")
            Toggle("Gõ tắt cả khi tắt gõ tiếng Việt", isOn: settings.binding(.useMacroInEnglishMode))
                .help("Vẫn có thể gõ tắt khi bạn đang ở chế độ Tiếng Anh")
            AutoCapsMacroToggle()
            Button("Bảng gõ tắt...") { AppWindow.macro.show() }
                .help("Bấm vào đây để cấu hình bảng gõ tắt")
        } trailing: {
            Toggle("Gõ nhanh (cc=ch, gg=gi, kk=kh, nn=ng, qq=qu, pp=ph, tt=th)", isOn: settings.binding(.quickTelex))
                .lineLimit(1)
                .help("Thay thế cc=ch, gg=gi, kk=kh, nn=ng, qq=qu, pp=ph, tt=th")
            Toggle("Gõ tắt phụ âm đầu: f→ph, j→gi, w→qu", isOn: settings.binding(.quickStartConsonant))
                .help("Thay thế nhanh các phụ âm đầu như f, j, w bằng ph, gi, qu.\nVí dụ: fải→phải, jảng→giảng, wên→quên")
            Toggle("Gõ tắt phụ âm cuối: g→ng, h→nh, k→ch", isOn: settings.binding(.quickEndConsonant))
                .help("Thay thế nhanh các phụ âm cuối như g, h, k bằng ng, nh, ch.\nVí dụ: trươg→trương, nhah→nhanh, bák→bách")
        }
    }

    private var systemTab: some View {
        TwoColumns {
            Toggle("Hiện biểu tượng trên thanh Dock", isOn: settings.binding(.showIconOnDock))
                .help("Hiện biểu tượng OpenKeyNext trên thanh Dock của máy bạn")
            Toggle("Bật bảng này khi khởi động", isOn: settings.binding(.showUIOnStartup))
                .help("Hiện bảng điều khiển này mỗi khi chạy chương trình")
            Toggle("Biểu tượng hiện đại trên thanh menu", isOn: settings.binding(.grayIcon))
                .help("Bật biểu tượng đen trắng để phù hợp hơn với Dark Mode")
            Toggle("Khởi động cùng macOS", isOn: settings.binding(.runOnStartup))
                .help("Tự động chạy chương trình mỗi khi mở máy")
        } trailing: {
            Toggle("Sửa lỗi trên Chromium (beta)", isOn: settings.binding(.fixChromiumBrowser))
                .disabled(!settings.isOn(.fixRecommendBrowser))
                .help("Sửa lỗi bị đúp từ trên các trình duyệt Chromium bao gồm Google Chrome, Brave, Microsoft Edge. Tính năng này đang được thử nghiệm. Cần bật tính năng \"Sửa lỗi gợi ý\" để hỗ trợ tính năng này.")
            Toggle("Gửi từng phím (bật nếu bị lỗi)", isOn: settings.binding(.sendKeyStepByStep))
                .help("Mặc định nên tắt, với các ứng dụng gặp lỗi thì thử bật tính năng này lên")
            Toggle("Kiểm tra bản mới lúc khởi động", isOn: $settings.checkUpdateOnStartup)
                .help("Tự động kiểm tra phiên bản mới nhất mỗi khi khởi chạy OpenKeyNext")
            CheckNewVersionButton(appWindow: .controlPanel)
                .help("Bấm vào đây để kiểm tra phiên bản mới của OpenKeyNext")
        } footer: {
            if canImportOriginalSettings {
                Button("Nhập từ OpenKey gốc...", action: confirmImport)
                    .help("Lấy cài đặt và bảng gõ tắt của bản OpenKey gốc từng dùng trên máy này")
            }
            Toggle("Tương thích Telex trên các Layout khác (Dvorak, Coleman, ...)", isOn: settings.binding(.performLayoutCompat))
                .help("(Thử nghiệm) Cho phép gõ Telex trên các Keyboard Layout khác nhau như Dvorak, Coleman, etc. Chỉ bật khi dùng Telex với các keyboard layout khác QWERTY")
        }
    }

    private var infoTab: some View {
        HStack(alignment: .top, spacing: 12) {
            Image(nsImage: NSApp.applicationIconImage)
                .resizable()
                .frame(width: 64, height: 64)
            VStack(alignment: .leading, spacing: 10) {
                Text("OpenKeyNext - Bộ gõ Tiếng Việt cho macOS").font(.headline)
                Grid(alignment: .leading, verticalSpacing: 4) {
                    GridRow {
                        Text("Trang chủ")
                        WebLink(address: OPENKEY_REPO_URL)
                    }
                    GridRow {
                        Text("OpenKey gốc")
                        WebLink(address: ORIGINAL_OPENKEY_REPO_URL)
                    }
                }
                Text(AppInfo.versionDescription)
                Text("OpenKeyNext là phần mềm mã nguồn mở và được phát hành miễn phí. Bạn có thể góp ý, báo lỗi hoặc yêu cầu tính năng mới trên GitHub.")
                    .fixedSize(horizontal: false, vertical: true)
                HStack {
                    Text("Dựa trên OpenKey © 2019 Mai Vũ Tuyên")
                    Spacer()
                    Button("Mã nguồn...") { NSWorkspace.shared.open(URL(string: OPENKEY_REPO_URL)!) }
                }
            }
        }
        .padding(16)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }

    private func confirmImport() {
        let alert = NSAlert()
        alert.messageText = "Nhập cài đặt và bảng gõ tắt từ OpenKey gốc?"
        alert.informativeText = "Cài đặt hiện tại sẽ được thay bằng cài đặt của bản gốc. Từ gõ tắt đang có được giữ nguyên, chỉ thêm những từ còn thiếu."
        alert.addButton(withTitle: "Nhập")
        alert.addButton(withTitle: "Không")
        alert.beginSheetModal(for: AppWindow.controlPanel.window) { response in
            if response == .alertFirstButtonReturn {
                OriginalOpenKey.importSettings()
            }
        }
    }

    private func confirmDefaultConfig() {
        let alert = NSAlert()
        alert.messageText = "Bạn có chắc chắn muốn thiết lập lại cấu hình mặc định?"
        alert.addButton(withTitle: "Có")
        alert.addButton(withTitle: "Không")
        alert.beginSheetModal(for: AppWindow.controlPanel.window) { response in
            if response == .alertFirstButtonReturn {
                appDelegate.loadDefaultConfig()
                settings.set(.showUIOnStartup, to: false)
            }
        }
    }
}

/// The layout of a settings tab: two columns, and an optional full-width row below them.
private struct TwoColumns<Leading: View, Trailing: View, Footer: View>: View {
    @ViewBuilder let leading: Leading
    @ViewBuilder let trailing: Trailing
    @ViewBuilder let footer: Footer

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack(alignment: .top, spacing: 12) {
                VStack(alignment: .leading, spacing: 16) { leading }
                    .frame(maxWidth: .infinity, alignment: .leading)
                VStack(alignment: .leading, spacing: 16) { trailing }
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            footer
        }
        .padding(16)
        .frame(maxHeight: .infinity, alignment: .top)
    }
}

extension TwoColumns where Footer == EmptyView {
    init(@ViewBuilder leading: () -> Leading, @ViewBuilder trailing: () -> Trailing) {
        self.init(leading: leading, trailing: trailing, footer: { EmptyView() })
    }
}
