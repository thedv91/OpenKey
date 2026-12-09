//
//  AppSettings.swift
//  OpenKey
//

import Combine
import SwiftUI

/// An on/off setting, saved in UserDefaults as 0 or 1. `apply` passes the saved value to the code that acts on it.
struct SwitchSetting {
    let key: String
    var apply: (Int32) -> Void = { _ in }
}

extension SwitchSetting {
    static let modernOrthography = SwitchSetting(key: "ModernOrthography") { vUseModernOrthography = $0 }
    static let fixRecommendBrowser = SwitchSetting(key: "FixRecommendBrowser") { vFixRecommendBrowser = $0 }
    static let upperCaseFirstChar = SwitchSetting(key: "UpperCaseFirstChar") { vUpperCaseFirstChar = $0 }
    static let smartSwitchKey = SwitchSetting(key: "UseSmartSwitchKey") { vUseSmartSwitchKey = $0 }
    static let rememberCode = SwitchSetting(key: "vRememberCode") { vRememberCode = $0 }
    static let otherLanguage = SwitchSetting(key: "vOtherLanguage") { vOtherLanguage = $0 }
    static let checkSpelling = SwitchSetting(key: "Spelling") {
        vCheckSpelling = $0
        OnSpellCheckingChanged()
    }
    static let restoreIfInvalidWord = SwitchSetting(key: "RestoreIfInvalidWord") { vRestoreIfWrongSpelling = $0 }
    static let allowConsonantZFWJ = SwitchSetting(key: "vAllowConsonantZFWJ") { vAllowConsonantZFWJ = $0 }
    static let tempOffSpelling = SwitchSetting(key: "vTempOffSpelling") { vTempOffSpelling = $0 }
    static let tempOffOpenKey = SwitchSetting(key: "vTempOffOpenKey") { vTempOffOpenKey = $0 }
    static let restoreOnEsc = SwitchSetting(key: "vRestoreOnEsc") { vRestoreOnEsc = $0 }
    static let restoreEnglishWord = SwitchSetting(key: "vRestoreEnglishWord") {
        vRestoreEnglishWord = $0
        OnRestoreEnglishWordChanged()
    }
    static let autoSwitchLanguage = SwitchSetting(key: "vAutoSwitchLanguage") { vAutoSwitchLanguage = $0 }

    static let useMacro = SwitchSetting(key: "UseMacro") { vUseMacro = $0 }
    static let useMacroInEnglishMode = SwitchSetting(key: "UseMacroInEnglishMode") { vUseMacroInEnglishMode = $0 }
    static let autoCapsMacro = SwitchSetting(key: "vAutoCapsMacro") { vAutoCapsMacro = $0 }
    static let quickTelex = SwitchSetting(key: "QuickTelex") { vQuickTelex = $0 }
    static let quickStartConsonant = SwitchSetting(key: "vQuickStartConsonant") { vQuickStartConsonant = $0 }
    static let quickEndConsonant = SwitchSetting(key: "vQuickEndConsonant") { vQuickEndConsonant = $0 }

    static let showIconOnDock = SwitchSetting(key: "vShowIconOnDock") {
        vShowIconOnDock = $0
        if $0 == 0 {
            AppWindow.controlPanel.close()
        }
        appDelegate.showIcon(onDock: $0 != 0)
    }
    static let showUIOnStartup = SwitchSetting(key: "ShowUIOnStartup")
    static let grayIcon = SwitchSetting(key: "GrayIcon") { appDelegate.setGrayIcon($0 != 0) }
    static let runOnStartup = SwitchSetting(key: "RunOnStartup") { appDelegate.setRunOnStartup($0 != 0) }
    static let performLayoutCompat = SwitchSetting(key: "vPerformLayoutCompat") { vPerformLayoutCompat = $0 }
    static let fixChromiumBrowser = SwitchSetting(key: "vFixChromiumBrowser") { vFixChromiumBrowser = $0 }
    static let sendKeyStepByStep = SwitchSetting(key: "SendKeyStepByStep") { vSendKeyStepByStep = $0 }
    static let dontCheckUpdate = SwitchSetting(key: "DontCheckUpdate")

    //despite its name, this key stores 1 when the alert is wanted; OpenKeyInit reads it the same way
    static let convertAlert = SwitchSetting(key: "convertToolDontAlertWhenCompleted") { convertToolDontAlertWhenCompleted = $0 == 0 }
    static let convertRemoveMark = SwitchSetting(key: "convertToolRemoveMark") { convertToolRemoveMark = $0 != 0 }
    static let convertToAllCaps = SwitchSetting(key: "convertToolToAllCaps") { convertToolToAllCaps = $0 != 0 }
    static let convertToAllNonCaps = SwitchSetting(key: "convertToolToAllNonCaps") { convertToolToAllNonCaps = $0 != 0 }
    static let convertToCapsFirstLetter = SwitchSetting(key: "convertToolToCapsFirstLetter") { convertToolToCapsFirstLetter = $0 != 0 }
    static let convertToCapsEachWord = SwitchSetting(key: "convertToolToCapsEachWord") { convertToolToCapsEachWord = $0 != 0 }

    /// At most one of these can be on.
    static let convertLetterCases = [convertToAllCaps, convertToAllNonCaps, convertToCapsFirstLetter, convertToCapsEachWord]
}

/// Connects the SwiftUI views to the saved settings. UserDefaults and the engine variables hold the values;
/// this class only tells the views when to read them again.
@objc final class AppSettings: NSObject, ObservableObject {
    @objc static let shared = AppSettings()

    let objectWillChange = ObservableObjectPublisher()

    private let defaults = UserDefaults.standard

    /// Call after changing a setting outside the views, for example from the menu or a hot key.
    @objc func refresh() {
        objectWillChange.send()
    }

    // MARK: On/off settings

    func isOn(_ setting: SwitchSetting) -> Bool {
        defaults.integer(forKey: setting.key) != 0
    }

    func set(_ setting: SwitchSetting, to isOn: Bool) {
        defaults.set(isOn ? 1 : 0, forKey: setting.key)
        setting.apply(isOn ? 1 : 0)
        refresh()
    }

    func binding(_ setting: SwitchSetting) -> Binding<Bool> {
        Binding(get: { self.isOn(setting) }, set: { self.set(setting, to: $0) })
    }

    var checkUpdateOnStartup: Bool {
        get { !isOn(.dontCheckUpdate) }
        set { set(.dontCheckUpdate, to: !newValue) }
    }

    func letterCaseBinding(_ letterCase: SwitchSetting) -> Binding<Bool> {
        Binding(get: { self.isOn(letterCase) }, set: { isOn in
            SwitchSetting.convertLetterCases.forEach { self.set($0, to: false) }
            self.set(letterCase, to: isOn)
        })
    }

    // MARK: Typing mode

    var isVietnamese: Bool {
        get { defaults.integer(forKey: "InputMethod") == 1 }
        set {
            if newValue != isVietnamese {
                appDelegate.onInputMethodSelected()
            }
        }
    }

    var inputType: Int {
        get { defaults.integer(forKey: "InputType") }
        set { appDelegate.onInputTypeSelectedIndex(Int32(newValue)) }
    }

    var codeTable: Int {
        get { defaults.integer(forKey: "CodeTable") }
        set { appDelegate.onCodeTableChanged(Int32(newValue)) }
    }

    var switchHotKey: HotKey {
        get { HotKey(status: vSwitchKeyStatus) }
        set {
            vSwitchKeyStatus = newValue.status
            defaults.set(Int(newValue.status), forKey: "SwitchKeyStatus")
            refresh()
        }
    }

    // MARK: Rules for single apps

    /// Maps a bundle identifier to its APP_RULE_ bits. An app without any bit stays in the list until it is removed.
    var appRules: [String: Int] {
        get { defaults.dictionary(forKey: "appRules") as? [String: Int] ?? [:] }
        set {
            defaults.set(newValue, forKey: "appRules")
            OnAppRulesChanged()
            appDelegate.refreshStatusMenu()
            refresh()
        }
    }

    func appRuleBinding(_ rule: Int32, for bundleID: String) -> Binding<Bool> {
        let bit = Int(rule)
        return Binding(get: { self.appRules[bundleID, default: 0] & bit != 0 }, set: { isOn in
            let otherRules = self.appRules[bundleID, default: 0] & ~bit
            self.appRules[bundleID] = isOn ? otherRules | bit : otherRules
        })
    }

    // MARK: Convert tool

    var convertFromCode: Int {
        get { Int(convertToolFromCode) }
        set {
            convertToolFromCode = UInt8(newValue)
            defaults.set(newValue, forKey: "convertToolFromCode")
            refresh()
        }
    }

    var convertToCode: Int {
        get { Int(convertToolToCode) }
        set {
            convertToolToCode = UInt8(newValue)
            defaults.set(newValue, forKey: "convertToolToCode")
            refresh()
        }
    }

    /// Swaps the two code tables until the next launch; only picking a table from its menu saves it.
    func swapConvertCodes() {
        (convertToolFromCode, convertToolToCode) = (convertToolToCode, convertToolFromCode)
        refresh()
    }

    var convertHotKey: HotKey {
        get { HotKey(status: convertToolHotKey) }
        set {
            convertToolHotKey = newValue.status
            defaults.set(Int(newValue.status), forKey: "convertToolHotKey")
            appDelegate.setQuickConvertString()
            refresh()
        }
    }
}
