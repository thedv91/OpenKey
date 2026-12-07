//
//  OriginalOpenKey.swift
//  OpenKey
//

import Foundation

/// The settings left on this Mac by the original OpenKey, which saves them under another bundle identifier.
@objc final class OriginalOpenKey: NSObject {
    /// Both apps give these keys the same meaning.
    private static let sharedKeys = [
        "InputMethod", "InputType", "CodeTable", "SwitchKeyStatus", "Spelling", "ModernOrthography", "QuickTelex",
        "RestoreIfInvalidWord", "FixRecommendBrowser", "UseMacro", "UseMacroInEnglishMode", "vAutoCapsMacro",
        "SendKeyStepByStep", "UseSmartSwitchKey", "UpperCaseFirstChar", "vTempOffSpelling", "vAllowConsonantZFWJ",
        "vQuickStartConsonant", "vQuickEndConsonant", "vRememberCode", "vOtherLanguage", "vTempOffOpenKey",
        "vShowIconOnDock", "ShowUIOnStartup", "GrayIcon", "RunOnStartup", "vPerformLayoutCompat",
        "vFixChromiumBrowser", "convertToolDontAlertWhenCompleted", "convertToolRemoveMark", "convertToolToAllCaps",
        "convertToolToAllNonCaps", "convertToolToCapsFirstLetter", "convertToolToCapsEachWord",
        "convertToolFromCode", "convertToolToCode", "convertToolHotKey",
    ]

    private static var savedSettings: [String: Any] {
        UserDefaults.standard.persistentDomain(forName: ORIGINAL_OPENKEY_BUNDLE) ?? [:]
    }

    @objc static var hasSettings: Bool {
        savedSettings["NonFirstTime"] != nil
    }

    /// Replaces the settings of this app and adds the missing macros.
    @objc static func importSettings() {
        let settings = savedSettings
        let defaults = UserDefaults.standard
        for key in sharedKeys {
            if let value = settings[key] as? Int {
                defaults.set(value, forKey: key)
            }
        }
        if let macroData = settings["macroData"] as? Data {
            MacroTable.addSavedMacros(macroData)
        }
        //the language remembered for each app; what this app has learned itself is newer
        if defaults.data(forKey: "smartSwitchKey") == nil, let smartSwitchKey = settings["smartSwitchKey"] as? Data {
            defaults.set(smartSwitchKey, forKey: "smartSwitchKey")
        }
        appDelegate.reloadSettings()
    }
}
