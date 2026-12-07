//
//  MacroTable.mm
//  OpenKey
//

#import "MacroTable.h"
#include "Engine.h"

@implementation MacroEntry

-(instancetype)initWithText:(const string&)text content:(const string&)content {
    self = [super init];
    if (self) {
        //an imported file may hold bytes that are not valid UTF-8
        _text = [NSString stringWithUTF8String:text.c_str()] ?: @"";
        _content = [NSString stringWithUTF8String:content.c_str()] ?: @"";
    }
    return self;
}

@end

@implementation MacroTable

+(NSArray<MacroEntry*>*)allEntries {
    vector<vector<Uint32>> keys;
    vector<string> texts;
    vector<string> contents;
    getAllMacro(keys, texts, contents);
    
    NSMutableArray<MacroEntry*>* entries = [NSMutableArray arrayWithCapacity:texts.size()];
    for (size_t i = 0; i < texts.size(); i++) {
        [entries addObject:[[MacroEntry alloc] initWithText:texts[i] content:contents[i]]];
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
    vector<vector<Uint32>> keys;
    vector<string> texts;
    vector<string> contents;
    getAllMacro(keys, texts, contents);
    
    initMacroMap((const Byte*)macroData.bytes, (int)macroData.length);
    for (size_t i = 0; i < texts.size(); i++) {
        addMacro(texts[i], contents[i]);
    }
    [self save];
}

+(void)save {
    vector<Byte> macroData;
    getMacroSaveData(macroData);
    NSData* data = [NSData dataWithBytes:macroData.data() length:macroData.size()];
    [[NSUserDefaults standardUserDefaults] setObject:data forKey:@"macroData"];
}

@end
