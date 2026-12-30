/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `UIImagePickerController`

use crate::frameworks::foundation::NSInteger;
use crate::objc::{id, nil, objc_classes, ClassExports};

type UIImagePickerControllerSourceType = NSInteger;

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

// TODO: should extend UINavigationController, which extends
//       UIViewController.
@implementation UIImagePickerController: UIViewController

+ (bool)isSourceTypeAvailable:(UIImagePickerControllerSourceType)_type {
    // For now, simply claim no sources are available.
    // TODO: support some sources.
    false
}

- (())setDelegate:(id)_delegate {
    // TODO
}
- (id)delegate {
    nil
}

- (())setSourceType:(UIImagePickerControllerSourceType)source_type {
    log_dbg!(
        "TODO: [(UIImagePickerController*){:?} setSourceType:{}]",
        this,
        source_type
    );
}
- (UIImagePickerControllerSourceType)sourceType {
    0 // UIImagePickerControllerSourceTypePhotoLibrary
}

- (())setAllowsImageEditing:(bool)allows {
    log_dbg!(
        "TODO: [(UIImagePickerController*){:?} setAllowsImageEditing:{}]",
        this,
        allows
    );
}
- (bool)allowsImageEditing {
    false
}

- (())setAllowsEditing:(bool)allows {
    log_dbg!(
        "TODO: [(UIImagePickerController*){:?} setAllowsEditing:{}]",
        this,
        allows
    );
}
- (bool)allowsEditing {
    false
}

@end

};
