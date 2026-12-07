//
//  MacroTable.h
//  OpenKey
//

#import <Foundation/Foundation.h>

NS_ASSUME_NONNULL_BEGIN

@interface MacroEntry : NSObject
@property (readonly, copy) NSString *text;
@property (readonly, copy) NSString *content;
@end

/// The engine's macro list. Every change is also saved to NSUserDefaults.
@interface MacroTable : NSObject
+(NSArray<MacroEntry*>*)allEntries;
+(BOOL)contains:(NSString*)text;
+(void)add:(NSString*)text content:(NSString*)content;
+(BOOL)remove:(NSString*)text;
+(void)importFile:(NSString*)path keepingExisting:(BOOL)keepExisting;
+(void)exportFile:(NSString*)path;
/// Adds macros saved by another OpenKey ("macroData" in its settings). A macro that already exists here is kept.
+(void)addSavedMacros:(NSData*)macroData;
@end

NS_ASSUME_NONNULL_END
