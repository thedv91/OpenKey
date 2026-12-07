//
//  AppDelegate.h
//  ModernKey
//
//  Created by Tuyen on 1/18/19.
//  Copyright © 2019 Tuyen Mai. All rights reserved.
//

#import <Cocoa/Cocoa.h>

#define OPENKEY_BUNDLE @"io.github.thedv91.openkey"
#define ORIGINAL_OPENKEY_BUNDLE @"com.tuyenmai.openkey"

@interface AppDelegate : NSObject <NSApplicationDelegate>

-(void)onImputMethodChanged:(BOOL)willNotify;
-(void)onInputMethodSelected;
-(void)onInputTypeSelected:(id)sender;
-(void)onCodeSelected:(id)sender;

-(void)askPermission;

-(void)onInputTypeSelectedIndex:(int)index;
-(void)onCodeTableChanged:(int)index;

-(void)setRunOnStartup:(BOOL)val;
-(void)loadDefaultConfig;
-(void)reloadSettings;
-(void)refreshStatusMenu;

-(void)setGrayIcon:(BOOL)val;

-(void)onControlPanelSelected;
-(void)onConvertTool;
-(void)onMacroSelected;
-(void)onAboutSelected;
-(void)onQuickConvert;
-(void)setQuickConvertString;

-(void)showIconOnDock:(BOOL)val;
@end

extern AppDelegate* appDelegate;

