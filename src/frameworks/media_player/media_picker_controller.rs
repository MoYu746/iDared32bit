/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `MPMediaPickerController`.

use crate::frameworks::foundation::NSUInteger;
use crate::objc::{id, msg, nil, objc_classes, ClassExports};

type MPMediaType = NSUInteger;

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation MPMediaPickerController: UIViewController

- (id)initWithMediaTypes:(MPMediaType)media_types {
    log!(
        "TODO: [(MPMediaPickerController*){:?} initWithMediaTypes:{}]",
        this,
        media_types
    );
    msg![env; this init]
}

- (())setDelegate:(id)delegate {
    log_dbg!(
        "TODO: [(MPMediaPickerController*){:?} setDelegate:{:?}]",
        this,
        delegate
    );
}
- (id)delegate {
    nil
}

- (())setAllowsPickingMultipleItems:(bool)allows {
    log_dbg!(
        "TODO: [(MPMediaPickerController*){:?} setAllowsPickingMultipleItems:{}]",
        this,
        allows
    );
}
- (bool)allowsPickingMultipleItems {
    false
}

- (())setPrompt:(id)prompt {
    log_dbg!(
        "TODO: [(MPMediaPickerController*){:?} setPrompt:{:?}]",
        this,
        prompt
    );
}
- (id)prompt {
    nil
}

@end

};
