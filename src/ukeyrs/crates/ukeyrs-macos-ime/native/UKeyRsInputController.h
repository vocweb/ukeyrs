#ifndef UKEYRS_INPUT_CONTROLLER_H
#define UKEYRS_INPUT_CONTROLLER_H

#import <InputMethodKit/InputMethodKit.h>

@interface UKeyRsInputController : IMKInputController {
    uint64_t _sessionId;
    uint64_t _generation;
    uint64_t _clientToken;
    __weak id _lastClient;
    BOOL _active;
}

@end

#endif /* UKEYRS_INPUT_CONTROLLER_H */
