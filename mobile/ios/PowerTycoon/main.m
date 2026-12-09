#import <UIKit/UIKit.h>

// Implemented in Rust (mobile/src/lib.rs). winit runs UIApplicationMain internally.
extern void main_rs(void);

int main(int argc, char *argv[]) {
    main_rs();
    return 0;
}
