/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! The Message UI framework.

use crate::dyld::{ConstantExports, HostConstant, HostDylib};
use crate::objc::{id, nil, objc_classes, release, ClassExports};

pub const DYLIB: HostDylib = HostDylib {
    path: "/System/Library/Frameworks/MessageUI.framework/MessageUI",
    aliases: &[],
    class_exports: &[CLASSES],
    constant_exports: &[CONSTANTS],
    function_exports: &[],
};

const MFMailComposeErrorDomain: &str = "MFMailComposeErrorDomain";
const MFMessageComposeViewControllerTextMessageAvailabilityDidChangeNotification: &str =
    "MFMessageComposeViewControllerTextMessageAvailabilityDidChangeNotification";
const MFMessageComposeViewControllerTextMessageAvailabilityKey: &str =
    "MFMessageComposeViewControllerTextMessageAvailabilityKey";

const CONSTANTS: ConstantExports = &[
    (
        "_MFMailComposeErrorDomain",
        HostConstant::NSString(MFMailComposeErrorDomain),
    ),
    (
        "_MFMessageComposeViewControllerTextMessageAvailabilityDidChangeNotification",
        HostConstant::NSString(
            MFMessageComposeViewControllerTextMessageAvailabilityDidChangeNotification,
        ),
    ),
    (
        "_MFMessageComposeViewControllerTextMessageAvailabilityKey",
        HostConstant::NSString(MFMessageComposeViewControllerTextMessageAvailabilityKey),
    ),
];

const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation MFMailComposeViewController: UINavigationController

+ (bool)canSendMail {
    false
}

- (id)init {
    log!(
        "[(MFMailComposeViewController*){:?} init]: mail is unavailable, returning nil",
        this,
    );
    release(env, this);
    nil
}

@end

@implementation MFMessageComposeViewController: UINavigationController

+ (bool)canSendText {
    false
}

- (id)init {
    log!(
        "[(MFMessageComposeViewController*){:?} init]: text messaging is unavailable, returning nil",
        this,
    );
    release(env, this);
    nil
}

@end

};
