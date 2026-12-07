//
//  MacroTable.mm
//  OpenKey
//

#import "MacroTable.h"
#include "Engine.h"

@implementation MacroEntry

-(instancetype)initWithText:(const char*)text content:(const char*)content {
    self = [super init];
    if (self) {
        //an imported file may hold bytes that are not valid UTF-8
        _text = (text != NULL ? [NSString stringWithUTF8String:text] : nil) ?: @"";
        _content = (content != NULL ? [NSString stringWithUTF8String:content] : nil) ?: @"";
    }
    return self;
}

@end

@implementation MacroTable

+(NSArray<MacroEntry*>*)allEntries {
    const size_t count = macroCount();
    NSMutableArray<MacroEntry*>* entries = [NSMutableArray arrayWithCapacity:count];
    for (size_t i = 0; i < count; i++) {
        [entries addObject:[[MacroEntry alloc] initWithText:macroTextAt(i) content:macroContentAt(i)]];
    }
    return entries;
}

+(BOOL)contains:(NSString*)text {
    return hasMacro(text.UTF8String);
}

+(void)add:(NSString*)text content:(NSString*)content {
    addMacro(text.UTF8String, content.UTF8String);
    [self save];
}

+(BOOL)remove:(NSString*)text {
    if (!deleteMacro(text.UTF8String))
        return NO;
    [self save];
    return YES;
}

+(void)importFile:(NSString*)path keepingExisting:(BOOL)keepExisting {
    readFromFile(path.UTF8String, keepExisting);
    [self save];
}

+(void)exportFile:(NSString*)path {
    saveToFile(path.UTF8String);
}

+(void)addSavedMacros:(NSData*)macroData {
    mergeMacroMap((const Byte*)macroData.bytes, (int)macroData.length);
    [self save];
}

+(void)save {
    size_t size;
    const Byte* macroData = getMacroSaveData(&size);
    //NULL means the engine gave no answer; saving that would erase the saved macros
    if (macroData == NULL)
        return;
    NSData* data = [NSData dataWithBytes:macroData length:size];
    [[NSUserDefaults standardUserDefaults] setObject:data forKey:@"macroData"];
}

@end
