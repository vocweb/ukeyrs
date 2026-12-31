#import <Cocoa/Cocoa.h>
#import <Carbon/Carbon.h>
#import <InputMethodKit/InputMethodKit.h>
#include <string.h>

#import "UKeyRsInputController.h"
#import "ukeyrs_bridge.h"

@interface UKeyRsAppDelegate : NSObject <NSApplicationDelegate>
@end

@implementation UKeyRsAppDelegate

- (void)applicationWillTerminate:(NSNotification *)notification {
    (void)notification;
    ukeyrs_bridge_shutdown();
}

@end

static IMKServer *gIMKServer = nil;
static UKeyRsAppDelegate *gAppDelegate = nil;

static int UKeyRsRegisterInputSource(void) {
    @autoreleasepool {
        NSBundle *bundle = [NSBundle mainBundle];
        NSURL *url = bundle.bundleURL;
        NSString *bundleID = bundle.bundleIdentifier;
        if (url == nil || bundleID == nil) {
            fprintf(stderr, "cannot resolve bundle URL or identifier\n");
            return 1;
        }
        OSStatus status = TISRegisterInputSource((__bridge CFURLRef)url);
        CFArrayRef all = TISCreateInputSourceList(NULL, true);
        CFIndex total = all != NULL ? CFArrayGetCount(all) : -1;
        CFIndex matches = 0;
        if (all != NULL) {
            for (CFIndex index = 0; index < total; index++) {
                TISInputSourceRef source = (TISInputSourceRef)CFArrayGetValueAtIndex(all, index);
                CFTypeRef property = TISGetInputSourceProperty(source, kTISPropertyBundleID);
                if (property != NULL && CFGetTypeID(property) == CFStringGetTypeID() &&
                    [(__bridge NSString *)property isEqualToString:bundleID]) {
                    matches++;
                }
            }
            CFRelease(all);
        }
        printf("TISRegisterInputSource status=%d bundle_id=%s sources=%ld total=%ld\n",
               (int)status, bundleID.UTF8String, (long)matches, (long)total);
        return status == noErr ? 0 : 1;
    }
}

int main(int argc, const char *argv[]) {
    for (int index = 1; index < argc; index++) {
        if (strcmp(argv[index], "--register-input-source") == 0) {
            return UKeyRsRegisterInputSource();
        }
    }
    @autoreleasepool {
        NSApplication *application = [NSApplication sharedApplication];
        [application setActivationPolicy:NSApplicationActivationPolicyAccessory];

        if (ukeyrs_bridge_init(NULL, 0) != UKEYRS_STATUS_OK) {
            return 1;
        }

        NSString *connectionName = [[NSBundle mainBundle] objectForInfoDictionaryKey:@"InputMethodConnectionName"];
        if (connectionName == nil) {
            connectionName = @"com.vocweb.inputmethod.ukeyrs_Connection";
        }
        NSString *bundleIdentifier = [[NSBundle mainBundle] bundleIdentifier];
        gIMKServer = [[IMKServer alloc] initWithName:connectionName bundleIdentifier:bundleIdentifier];
        if (gIMKServer == nil) {
            ukeyrs_bridge_shutdown();
            return 1;
        }

        // NSApplication.delegate は弱参照なので、実行中は静的変数で強参照を保ちます。
        // NSApplication.delegate là tham chiếu yếu nên giữ tham chiếu mạnh bằng biến tĩnh trong lúc chạy.
        gAppDelegate = [[UKeyRsAppDelegate alloc] init];
        application.delegate = gAppDelegate;
        [application run];
        ukeyrs_bridge_shutdown();
    }
    return 0;
}
