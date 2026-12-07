//
//  AboutView.swift
//  OpenKey
//

import SwiftUI

struct AboutView: View {
    @EnvironmentObject private var settings: AppSettings

    var body: some View {
        HStack(alignment: .top, spacing: 16) {
            Image(nsImage: NSApp.applicationIconImage)
                .resizable()
                .frame(width: 96, height: 96)
            VStack(alignment: .leading, spacing: 10) {
                Text("OpenKeyNext").font(.largeTitle)
                Text("Bộ gõ Tiếng Việt dành cho macOS")
                Text(AppInfo.versionDescription)
                Grid(alignment: .leading, verticalSpacing: 4) {
                    GridRow {
                        Text("Trang chủ:")
                        WebLink(address: OPENKEY_REPO_URL)
                    }
                    GridRow {
                        Text("Phiên bản mới:")
                        WebLink(address: OPENKEY_RELEASES_URL)
                    }
                    GridRow {
                        Text("OpenKey gốc:")
                        WebLink(address: ORIGINAL_OPENKEY_REPO_URL)
                    }
                }
                Toggle("Kiểm tra bản mới khi khởi động", isOn: $settings.checkUpdateOnStartup)
                HStack {
                    CheckNewVersionButton(appWindow: .about)
                    Spacer()
                    Text("Dựa trên OpenKey © 2019 Mai Vũ Tuyên")
                }
            }
        }
        .padding(20)
        .fixedSize()
    }
}
