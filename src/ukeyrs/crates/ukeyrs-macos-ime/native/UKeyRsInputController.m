#import "UKeyRsInputController.h"
#import "ukeyrs_bridge.h"

#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#include <string.h>

static NSString *const UKeyRsInputSourceID = @"com.vocweb.ukeyrs";
static NSString *const UKeyRsInputSourcePrefix = @"com.vocweb.ukeyrs.";

static BOOL UKeyRsInputSourceIsActive(void) {
    TISInputSourceRef source = TISCopyCurrentKeyboardInputSource();
    if (source == NULL) {
        return NO;
    }
    CFTypeRef identifier = TISGetInputSourceProperty(source, kTISPropertyInputSourceID);
    BOOL active = NO;
    if (identifier != NULL && CFGetTypeID(identifier) == CFStringGetTypeID()) {
        NSString *identifierString = (__bridge NSString *)identifier;
        active = [identifierString isEqualToString:UKeyRsInputSourceID] ||
                 [identifierString hasPrefix:UKeyRsInputSourcePrefix];
    }
    CFRelease(source);
    return active;
}

static uint32_t UKeyRsModifierBits(NSEventModifierFlags flags) {
    uint32_t bits = 0;
    if (flags & NSEventModifierFlagControl) {
        bits |= UKEYRS_MODIFIER_CONTROL;
    }
    if (flags & NSEventModifierFlagOption) {
        bits |= UKEYRS_MODIFIER_OPTION;
    }
    if (flags & NSEventModifierFlagShift) {
        bits |= UKEYRS_MODIFIER_SHIFT;
    }
    if (flags & NSEventModifierFlagCommand) {
        bits |= UKEYRS_MODIFIER_COMMAND;
    }
    if (flags & NSEventModifierFlagFunction) {
        bits |= UKEYRS_MODIFIER_FUNCTION;
    }
    if (flags & NSEventModifierFlagCapsLock) {
        bits |= UKEYRS_MODIFIER_CAPS_LOCK;
    }
    return bits;
}

static UkeyrsClientState UKeyRsReadClientState(id client) {
    UkeyrsClientState state = {0};
    state.supports_unicode = 1;
    if (client == nil) {
        state.supports_unicode = 0;
        return state;
    }
    if ([client respondsToSelector:@selector(supportsUnicode)]) {
        state.supports_unicode = [client supportsUnicode] ? 1u : 0u;
    }
    if ([client respondsToSelector:@selector(markedRange)]) {
        NSRange range = [client markedRange];
        if (range.location != NSNotFound && range.length > 0 && range.location <= UINT32_MAX &&
            range.length <= UINT32_MAX && range.location <= UINT32_MAX - range.length) {
            state.has_marked = 1;
            state.marked_location = (uint32_t)range.location;
            state.marked_length = (uint32_t)range.length;
        }
    }
    if ([client respondsToSelector:@selector(selectedRange)]) {
        NSRange range = [client selectedRange];
        if (range.location != NSNotFound && range.length <= UINT32_MAX &&
            range.location <= UINT32_MAX && range.location <= UINT32_MAX - range.length) {
            state.has_selection = 1;
            state.selection_location = (uint32_t)range.location;
            state.selection_length = (uint32_t)range.length;
        }
    }
    return state;
}

static NSUInteger UKeyRsExtractUTF8(NSString *text, char *buffer, size_t capacity) {
    if (text == nil || buffer == NULL || capacity < 2) {
        return 0;
    }
    NSUInteger used = 0;
    NSRange range = NSMakeRange(0, text.length);
    BOOL ok = [text getBytes:buffer
                   maxLength:capacity - 1
                  usedLength:&used
                    encoding:NSUTF8StringEncoding
                     options:0
                       range:range
              remainingRange:NULL];
    if (!ok || used >= capacity) {
        return 0;
    }
    buffer[used] = '\0';
    return used;
}

static NSImage *UKeyRsTemplateImage(NSString *name) {
    NSURL *url = [[NSBundle mainBundle] URLForResource:name withExtension:@"tiff"];
    if (url == nil) {
        return nil;
    }
    NSImage *image = [[NSImage alloc] initWithContentsOfURL:url];
    image.template = YES;
    image.size = NSMakeSize(16.0, 16.0);
    return image;
}

@implementation UKeyRsInputController

- (instancetype)initWithServer:(IMKServer *)server delegate:(id)delegate client:(id)inputClient {
    self = [super initWithServer:server delegate:delegate client:inputClient];
    if (self != nil) {
        _sessionId = 0;
        _generation = 0;
        _clientToken = 0;
        _lastClient = nil;
        _active = NO;
        uint64_t sessionId = 0;
        uint64_t generation = 0;
        if (ukeyrs_bridge_session_create(&sessionId, &generation) == UKEYRS_STATUS_OK) {
            _sessionId = sessionId;
            _generation = generation;
        }
    }
    return self;
}

- (void)destroySession {
    if (_sessionId != 0) {
        ukeyrs_bridge_session_destroy(_sessionId, _generation);
        _sessionId = 0;
        _generation = 0;
    }
}

- (void)dealloc {
    [self destroySession];
}

- (void)inputControllerWillClose {
    [self destroySession];
    [super inputControllerWillClose];
}

- (BOOL)decisionMatchesSession:(const UkeyrsDecision *)decision {
    return _sessionId != 0 && decision->session_id == _sessionId &&
           decision->generation == _generation && decision->client_token == _clientToken;
}

- (void)openPanelWithTarget:(uint32_t)target {
    NSBundle *bundle = [NSBundle mainBundle];
    NSURL *panelURL = nil;
    if (bundle.resourceURL != nil) {
        panelURL = [bundle.resourceURL URLByAppendingPathComponent:@"UKeyRsPanel.app"];
    }
    NSFileManager *manager = [NSFileManager defaultManager];
    if (panelURL == nil || ![manager fileExistsAtPath:panelURL.path]) {
        NSString *fallback = [NSHomeDirectory() stringByAppendingPathComponent:@"Library/Application Support/UKeyRs/UKeyRsPanel.app"];
        panelURL = [NSURL fileURLWithPath:fallback];
    }
    if (![manager fileExistsAtPath:panelURL.path]) {
        return;
    }
    NSString *targetArgument = @"main";
    if (target == UKEYRS_OPEN_SETTINGS) {
        targetArgument = @"settings";
    } else if (target == UKEYRS_OPEN_ABOUT) {
        targetArgument = @"about";
    }
    NSWorkspaceOpenConfiguration *configuration = [NSWorkspaceOpenConfiguration configuration];
    configuration.createsNewApplicationInstance = YES;
    configuration.arguments = @[@"--open", targetArgument];
    [[NSWorkspace sharedWorkspace] openApplicationAtURL:panelURL
                                          configuration:configuration
                                      completionHandler:nil];
}

- (void)applyDecision:(const UkeyrsDecision *)decision client:(id)client {
    if (decision->action != UKEYRS_ACTION_NONE && client != nil && _active &&
        client == _lastClient) {
        NSRange replacement = decision->has_replacement
            ? NSMakeRange(decision->replacement_location, decision->replacement_length)
            : NSMakeRange(NSNotFound, 0);
        NSString *text = @"";
        if (decision->text_len > 0) {
            NSData *data = [NSData dataWithBytes:decision->text length:decision->text_len];
            NSString *decoded = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
            if (decoded != nil) {
                text = decoded;
            }
        }
        switch (decision->action) {
            case UKEYRS_ACTION_SET_MARKED:
                if ([client respondsToSelector:@selector(setMarkedText:selectionRange:replacementRange:)]) {
                    NSRange selection = NSMakeRange(decision->selection_location, decision->selection_length);
                    [client setMarkedText:text selectionRange:selection replacementRange:replacement];
                }
                break;
            case UKEYRS_ACTION_CLEAR_MARKED:
                if ([client respondsToSelector:@selector(setMarkedText:selectionRange:replacementRange:)]) {
                    [client setMarkedText:@""
                           selectionRange:NSMakeRange(0, 0)
                         replacementRange:replacement];
                }
                break;
            case UKEYRS_ACTION_INSERT_TEXT:
                if ([client respondsToSelector:@selector(insertText:replacementRange:)]) {
                    [client insertText:text replacementRange:replacement];
                }
                break;
            default:
                break;
        }
    }
    if (decision->open_target != UKEYRS_OPEN_NONE) {
        [self openPanelWithTarget:decision->open_target];
    }
}

- (void)markClientUnverified:(id)client {
    if (_lastClient != client) {
        uint64_t nextToken = _clientToken + 1;
        UkeyrsDecision ignored = {0};
        if (_sessionId != 0) {
            (void)ukeyrs_bridge_client_changed(_sessionId, _generation, nextToken, &ignored);
        }
        _clientToken = nextToken;
        _lastClient = client;
    }
    _active = NO;
}

- (void)activateServer:(id)sender {
    [super activateServer:sender];
    if (_sessionId == 0 || sender == nil) {
        return;
    }
    _clientToken += 1;
    _lastClient = sender;
    _active = YES;
    UkeyrsClientState state = UKeyRsReadClientState(sender);
    UkeyrsDecision decision = {0};
    if (ukeyrs_bridge_activate(_sessionId, _generation, _clientToken, &state, &decision) == UKEYRS_STATUS_OK) {
        if ([self decisionMatchesSession:&decision]) {
            // 有効化直後は新クライアントへ書き込みません。
            // Ngay sau kích hoạt, không ghi vào client mới.
            _active = YES;
        }
    }
}

- (void)deactivateServer:(id)sender {
    if (_sessionId != 0 && _lastClient != nil && sender != _lastClient) {
        // 旧クライアントからの遅延 deactivate は新クライアント状態を壊しません。
        // Deactivate trễ từ client cũ không được phá trạng thái client mới.
        [super deactivateServer:sender];
        return;
    }
    if (_sessionId != 0 && _active && _lastClient != nil) {
        id client = sender ?: _lastClient;
        if (client == _lastClient) {
            UkeyrsClientState state = UKeyRsReadClientState(client);
            UkeyrsDecision decision = {0};
            if (ukeyrs_bridge_deactivate(_sessionId, _generation, _clientToken, &state, &decision) == UKEYRS_STATUS_OK &&
                [self decisionMatchesSession:&decision]) {
                [self applyDecision:&decision client:client];
            }
        }
    }
    _active = NO;
    _lastClient = nil;
    [super deactivateServer:sender];
}

- (void)commitComposition:(id)sender {
    if (_sessionId == 0) {
        return;
    }
    id client = sender ?: _lastClient;
    if (client == nil || client != _lastClient) {
        if (client != nil && _lastClient != nil && client != _lastClient && _active) {
            [self markClientUnverified:client];
        }
        // 確定要求でも未検証クライアントへは書き込みません。
        // Yêu cầu chốt cũng không ghi vào client chưa xác minh.
        return;
    }
    if (!_active) {
        return;
    }
    UkeyrsClientState state = UKeyRsReadClientState(client);
    UkeyrsDecision decision = {0};
    if (ukeyrs_bridge_commit_composition(_sessionId, _generation, _clientToken, &state, &decision) == UKEYRS_STATUS_OK &&
        [self decisionMatchesSession:&decision]) {
        [self applyDecision:&decision client:client];
    }
}

- (NSUInteger)recognizedEvents:(id)sender {
    (void)sender;
    // 単純なマウス移動で構成を確定させないためキー入力だけを受け取ります。
    // Chỉ nhận phím để di chuột đơn thuần không chốt vùng soạn.
    return NSEventMaskKeyDown;
}

- (BOOL)handleEvent:(NSEvent *)event client:(id)sender {
    if (_sessionId == 0 || sender == nil || event == nil) {
        return NO;
    }
    if (event.type != NSEventTypeKeyDown) {
        return NO;
    }
    if (sender != _lastClient) {
        if (_active && _lastClient != nil) {
            [self markClientUnverified:sender];
        }
        // 未検証の新しいクライアントへは書き込まず、キーをアプリへ返します。
        // Không ghi vào client mới chưa xác minh; trả phím cho ứng dụng.
        return NO;
    }
    if (!_active) {
        return NO;
    }

    UkeyrsClientState state = UKeyRsReadClientState(sender);
    char characters[256] = {0};
    char keyName[256] = {0};
    NSUInteger charactersLength = UKeyRsExtractUTF8(event.characters, characters, sizeof(characters));
    NSUInteger keyNameLength = UKeyRsExtractUTF8(event.charactersIgnoringModifiers, keyName, sizeof(keyName));
    UkeyrsKeyEvent rawEvent = {0};
    rawEvent.kind = 0;
    rawEvent.key_code = event.keyCode;
    rawEvent.modifiers = UKeyRsModifierBits(event.modifierFlags);
    rawEvent.is_repeat = event.isARepeat ? 1u : 0u;
    rawEvent.characters_utf8 = (const uint8_t *)characters;
    rawEvent.characters_len = charactersLength;
    rawEvent.key_name_utf8 = (const uint8_t *)keyName;
    rawEvent.key_name_len = keyNameLength;

    uint32_t sourceActive = UKeyRsInputSourceIsActive() ? 1u : 0u;
    UkeyrsDecision decision = {0};
    int32_t status = ukeyrs_bridge_handle_key(_sessionId, _generation, _clientToken, &rawEvent,
                                              &state, sourceActive, &decision);
    if (status != UKEYRS_STATUS_OK) {
        return NO;
    }
    if (![self decisionMatchesSession:&decision]) {
        return NO;
    }
    BOOL consumed = decision.consume != 0;
    if (sender == _lastClient) {
        [self applyDecision:&decision client:sender];
    }
    // ホストコールバックでクライアントが変わっても、消費したキーは再送しません。
    // Dù callback host đổi client, phím đã tiêu thụ không được gửi lại.
    return consumed ? YES : NO;
}

- (NSMenu *)menu {
    if (_sessionId == 0) {
        return [[NSMenu alloc] initWithTitle:@"UKeyRs"];
    }
    UkeyrsMenuSnapshot snapshot = {0};
    if (ukeyrs_bridge_menu_snapshot(&snapshot) != UKEYRS_STATUS_OK) {
        return [[NSMenu alloc] initWithTitle:@"UKeyRs"];
    }
    NSMenu *root = [[NSMenu alloc] initWithTitle:@"UKeyRs"];
    root.autoenablesItems = NO;
    NSMutableArray *containers = [NSMutableArray arrayWithCapacity:snapshot.count];
    for (uint32_t index = 0; index < snapshot.count; index++) {
        const UkeyrsMenuEntry *entry = &snapshot.entries[index];
        NSMenu *parentMenu = nil;
        if (entry->parent_index == UINT32_MAX) {
            parentMenu = root;
        } else if (entry->parent_index < containers.count) {
            id candidate = containers[entry->parent_index];
            if ([candidate isKindOfClass:[NSMenu class]]) {
                parentMenu = (NSMenu *)candidate;
            }
        }
        if (parentMenu == nil) {
            [containers addObject:[NSNull null]];
            continue;
        }
        if (entry->kind == UKEYRS_MENU_KIND_SEPARATOR) {
            [parentMenu addItem:[NSMenuItem separatorItem]];
            [containers addObject:[NSNull null]];
            continue;
        }
        NSUInteger labelLength = strnlen((const char *)entry->label, UKEYRS_MENU_LABEL_BYTES);
        NSString *label = [[NSString alloc] initWithBytes:entry->label
                                                   length:labelLength
                                                 encoding:NSUTF8StringEncoding];
        if (label == nil) {
            label = @"";
        }
        NSMenuItem *item = [[NSMenuItem alloc] initWithTitle:label action:NULL keyEquivalent:@""];
        item.tag = (NSInteger)entry->action_id;
        item.enabled = entry->enabled != 0;
        item.state = entry->checked ? NSControlStateValueOn : NSControlStateValueOff;
        if (entry->kind == UKEYRS_MENU_KIND_SECTION) {
            item.enabled = NO;
            NSDictionary *attributes = @{
                NSFontAttributeName : [NSFont boldSystemFontOfSize:12.0],
                NSForegroundColorAttributeName : [NSColor secondaryLabelColor]
            };
            item.attributedTitle = [[NSAttributedString alloc] initWithString:label attributes:attributes];
            [parentMenu addItem:item];
            [containers addObject:[NSNull null]];
            continue;
        }
        item.action = @selector(ukeyrsMenuAction:);
        item.target = self;
        NSUInteger shortcutLength = strnlen((const char *)entry->shortcut, UKEYRS_MENU_SHORTCUT_BYTES);
        if (shortcutLength > 0) {
            NSString *shortcut = [[NSString alloc] initWithBytes:entry->shortcut
                                                          length:shortcutLength
                                                        encoding:NSUTF8StringEncoding];
            if (shortcut.length > 0) {
                NSMutableAttributedString *title = [[NSMutableAttributedString alloc]
                    initWithString:label
                        attributes:@{NSFontAttributeName : [NSFont menuFontOfSize:0]}];
                [title appendAttributedString:[[NSAttributedString alloc]
                    initWithString:[NSString stringWithFormat:@"  %@", shortcut]
                        attributes:@{
                            NSFontAttributeName : [NSFont menuFontOfSize:0],
                            NSForegroundColorAttributeName : [NSColor tertiaryLabelColor]
                        }]];
                item.attributedTitle = title;
            }
        }
        if (entry->action_id == 1) {
            item.image = UKeyRsTemplateImage(@"UKeyRsV");
        } else if (entry->action_id == 2) {
            item.image = UKeyRsTemplateImage(@"UKeyRsE");
        }
        if (entry->kind == UKEYRS_MENU_KIND_SUBMENU) {
            NSMenu *submenu = [[NSMenu alloc] initWithTitle:label];
            submenu.autoenablesItems = NO;
            item.submenu = submenu;
            item.action = NULL;
            item.target = nil;
            [containers addObject:submenu];
        } else {
            [containers addObject:[NSNull null]];
        }
        [parentMenu addItem:item];
    }
    return root;
}

- (void)ukeyrsMenuAction:(id)sender {
    uint32_t actionId = 0;
    if ([sender isKindOfClass:[NSMenuItem class]]) {
        actionId = (uint32_t)((NSMenuItem *)sender).tag;
    } else if ([sender isKindOfClass:[NSDictionary class]]) {
        id item = ((NSDictionary *)sender)[kIMKCommandMenuItemName];
        if ([item isKindOfClass:[NSMenuItem class]]) {
            actionId = (uint32_t)((NSMenuItem *)item).tag;
        }
    }
    if (_sessionId == 0 || actionId == 0) {
        return;
    }
    id client = _lastClient;
    UkeyrsClientState state = UKeyRsReadClientState(client);
    UkeyrsDecision decision = {0};
    int32_t status = ukeyrs_bridge_apply_menu_action(_sessionId, _generation, _clientToken,
                                                     &state, actionId, &decision);
    if (status != UKEYRS_STATUS_OK || ![self decisionMatchesSession:&decision]) {
        return;
    }
    if (_active && client != nil && client == _lastClient) {
        [self applyDecision:&decision client:client];
    } else if (decision.open_target != UKEYRS_OPEN_NONE) {
        [self openPanelWithTarget:decision.open_target];
    }
}

- (void)doCommandBySelector:(SEL)aSelector commandDictionary:(NSDictionary *)infoDictionary {
    if (aSelector == @selector(ukeyrsMenuAction:)) {
        [self ukeyrsMenuAction:infoDictionary];
        return;
    }
    [super doCommandBySelector:aSelector commandDictionary:infoDictionary];
}

@end
