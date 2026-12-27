#import <UIKit/UIKit.h>
#import <objc/runtime.h>

// Implemented in Rust (mobile/src/lib.rs). winit runs UIApplicationMain internally.
extern void main_rs(void);
// Implemented in Rust (src/platform/insets.rs). Logical points.
extern void pt_set_safe_area(float top, float bottom, float left, float right);

// UIScene support. Apps built with the iOS 27 SDK are refused at launch unless they adopt the
// scene life cycle (UIApplicationSceneManifest in Info.plist). winit 0.30 creates its UIWindow
// without a scene, and such a window stays black, so attach it here. winit keeps listening to
// the UIApplication notifications, which UIKit still posts for scene-based apps.
// Remove this once Bevy ships a winit with scene support (rust-windowing/winit#4224).
static NSMutableArray<UIWindow *> *waiting;
static void (*original_show)(UIWindow *, SEL);

static UIWindowScene *connected_scene(void) {
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if ([scene isKindOfClass:UIWindowScene.class]) {
            return (UIWindowScene *)scene;
        }
    }
    return nil;
}

static void attach(UIWindow *window, UIWindowScene *scene) {
    window.windowScene = scene;
    window.frame = scene.coordinateSpace.bounds;
    NSLog(@"window attached to scene");
}

// Replaces -[UIWindow makeKeyAndVisible], which winit calls for every window it creates.
static void show(UIWindow *window, SEL cmd) {
    if (window.windowScene == nil) {
        UIWindowScene *scene = connected_scene();
        if (scene != nil) {
            attach(window, scene);
        } else if (![waiting containsObject:window]) {
            [waiting addObject:window];
        }
    }
    original_show(window, cmd);
}

static void report_insets(void) {
    // Next turn of the run loop, when the window has been laid out.
    dispatch_async(dispatch_get_main_queue(), ^{
        UIWindow *window = connected_scene().windows.firstObject;
        if (window != nil) {
            UIEdgeInsets i = window.safeAreaInsets;
            pt_set_safe_area(i.top, i.bottom, i.left, i.right);
        }
    });
}

static void install_scene_support(void) {
    waiting = [NSMutableArray new];
    Method method = class_getInstanceMethod(UIWindow.class, @selector(makeKeyAndVisible));
    original_show = (void (*)(UIWindow *, SEL))method_setImplementation(method, (IMP)show);

    NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
    [center addObserverForName:UISceneWillConnectNotification
                        object:nil
                         queue:nil
                    usingBlock:^(NSNotification *note) {
                        if (![note.object isKindOfClass:UIWindowScene.class]) {
                            return;
                        }
                        NSArray<UIWindow *> *windows = [waiting copy];
                        [waiting removeAllObjects];
                        for (UIWindow *window in windows) {
                            attach(window, note.object);
                            original_show(window, @selector(makeKeyAndVisible));
                        }
                    }];
    for (NSNotificationName name in @[
             UIApplicationDidBecomeActiveNotification, UIWindowDidBecomeKeyNotification,
             UIDeviceOrientationDidChangeNotification
         ]) {
        [center addObserverForName:name
                            object:nil
                             queue:nil
                        usingBlock:^(NSNotification *note) {
                            report_insets();
                        }];
    }
}

int main(int argc, char *argv[]) {
    @autoreleasepool {
        install_scene_support();
    }
    main_rs();
    return 0;
}
