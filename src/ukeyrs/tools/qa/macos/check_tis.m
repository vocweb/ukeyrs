// TIS の登録状態を読み取り専用で確認します。
// Đọc trạng thái đăng ký TIS ở chế độ chỉ đọc.

#import <Carbon/Carbon.h>
#import <Foundation/Foundation.h>

static NSString *CopyStringProperty(TISInputSourceRef source, CFStringRef key) {
    CFTypeRef value = TISGetInputSourceProperty(source, key);
    if (value == NULL || CFGetTypeID(value) != CFStringGetTypeID()) {
        return nil;
    }
    return [(__bridge NSString *)value copy];
}

static BOOL IsUKeyRsIdentifier(NSString *identifier, NSString *bundleID) {
    if (identifier == nil) {
        return NO;
    }
    return [identifier isEqualToString:bundleID] ||
           [identifier hasPrefix:[bundleID stringByAppendingString:@"."]];
}

static void PrintBoolProperty(TISInputSourceRef source, CFStringRef key, const char *name) {
    CFTypeRef value = TISGetInputSourceProperty(source, key);
    if (value != NULL && CFGetTypeID(value) == CFBooleanGetTypeID()) {
        printf(" %s=%s", name, CFBooleanGetValue((CFBooleanRef)value) ? "yes" : "no");
    }
}

int main(int argc, char **argv) {
    @autoreleasepool {
        NSString *bundleID = @"com.vocweb.inputmethod.ukeyrs";
        NSString *modeID = @"com.vocweb.inputmethod.ukeyrs.vietnamese";
        NSString *bundlePath = argc > 1 ? [NSString stringWithUTF8String:argv[1]]
                                        : [@"~/Library/Input Methods/UKeyRs.app" stringByExpandingTildeInPath];
        BOOL bundleExists = [[NSFileManager defaultManager] fileExistsAtPath:bundlePath];

        printf("bundle_path=%s\n", bundlePath.UTF8String);
        printf("bundle_exists=%s\n", bundleExists ? "yes" : "no");
        printf("expected_bundle_id=%s\n", bundleID.UTF8String);
        printf("expected_mode_id=%s\n", modeID.UTF8String);

        CFArrayRef all = TISCreateInputSourceList(NULL, true);
        long total = all != NULL ? CFArrayGetCount(all) : -1;
        printf("tis_total=%ld\n", total);

        NSUInteger matches = 0;
        if (all != NULL) {
            for (CFIndex index = 0; index < CFArrayGetCount(all); index++) {
                TISInputSourceRef source = (TISInputSourceRef)CFArrayGetValueAtIndex(all, index);
                NSString *sourceID = CopyStringProperty(source, kTISPropertyInputSourceID);
                NSString *sourceBundleID = CopyStringProperty(source, kTISPropertyBundleID);
                if (IsUKeyRsIdentifier(sourceID, bundleID) ||
                    [sourceBundleID isEqualToString:bundleID]) {
                    printf("ukeyrs_source[%lu]=%s bundle=%s", (unsigned long)matches,
                           sourceID != nil ? sourceID.UTF8String : "(null)",
                           sourceBundleID != nil ? sourceBundleID.UTF8String : "(null)");
                    PrintBoolProperty(source, kTISPropertyInputSourceIsEnabled, "enabled");
                    PrintBoolProperty(source, kTISPropertyInputSourceIsSelected, "selected");
                    PrintBoolProperty(source, kTISPropertyInputSourceIsEnableCapable,
                                      "enable_capable");
                    printf("\n");
                    matches++;
                }
            }
            CFRelease(all);
        }
        printf("ukeyrs_source_count=%lu\n", (unsigned long)matches);

        TISInputSourceRef current = TISCopyCurrentKeyboardInputSource();
        if (current != NULL) {
            NSString *currentID = CopyStringProperty(current, kTISPropertyInputSourceID);
            printf("current_source_id=%s\n",
                   currentID != nil ? currentID.UTF8String : "(null)");
            printf("current_is_ukeyrs=%s\n",
                   IsUKeyRsIdentifier(currentID, bundleID) ? "yes" : "no");
            CFRelease(current);
        } else {
            printf("current_source_id=(null)\n");
            printf("current_is_ukeyrs=no\n");
        }
        return matches > 0 ? 0 : 1;
    }
}
