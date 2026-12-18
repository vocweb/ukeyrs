#import <Cocoa/Cocoa.h>
#import <InputMethodKit/InputMethodKit.h>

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

int main(int argc, const char *argv[]) {
    (void)argc;
    (void)argv;
    @autoreleasepool {
        NSApplication *application = [NSApplication sharedApplication];
        [application setActivationPolicy:NSApplicationActivationPolicyAccessory];

        if (ukeyrs_bridge_init(NULL, 0) != UKEYRS_STATUS_OK) {
            return 1;
        }

        NSString *connectionName = [[NSBundle mainBundle] objectForInfoDictionaryKey:@"InputMethodConnectionName"];
        if (connectionName == nil) {
            connectionName = @"com.vocweb.ukeyrs_Connection";
        }
        NSString *bundleIdentifier = [[NSBundle mainBundle] bundleIdentifier];
        gIMKServer = [[IMKServer alloc] initWithName:connectionName bundleIdentifier:bundleIdentifier];
        if (gIMKServer == nil) {
            ukeyrs_bridge_shutdown();
            return 1;
        }

        UKeyRsAppDelegate *delegate = [[UKeyRsAppDelegate alloc] init];
        application.delegate = delegate;
        [application run];
        ukeyrs_bridge_shutdown();
    }
    return 0;
}
