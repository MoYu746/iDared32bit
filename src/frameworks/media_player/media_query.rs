/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `MPMediaQuery`, `MPMediaPredicate`, and `MPMediaPropertyPredicate`.

use crate::frameworks::foundation::NSInteger;
use crate::objc::{
    autorelease, id, msg, msg_class, nil, objc_classes, release, retain, ClassExports, HostObject,
    NSZonePtr,
};

type MPMediaGrouping = NSInteger;
type MPMediaPredicateComparison = NSInteger;

#[derive(Default)]
struct MPMediaQueryHostObject {
    grouping_type: MPMediaGrouping,
}
impl HostObject for MPMediaQueryHostObject {}

struct MPMediaPropertyPredicateHostObject {
    value: id,
    property: id,
    comparison_type: MPMediaPredicateComparison,
}
impl HostObject for MPMediaPropertyPredicateHostObject {}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation MPMediaPredicate: NSObject
@end

@implementation MPMediaPropertyPredicate: MPMediaPredicate

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(MPMediaPropertyPredicateHostObject {
        value: nil,
        property: nil,
        comparison_type: 0,
    });
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

+ (id)predicateWithValue:(id)value
             forProperty:(id)property {
    let comparison_type: MPMediaPredicateComparison = 0; // MPMediaPredicateComparisonEqualTo
    msg![env; this predicateWithValue:value
                          forProperty:property
                       comparisonType:comparison_type]
}

+ (id)predicateWithValue:(id)value
             forProperty:(id)property
          comparisonType:(MPMediaPredicateComparison)comparison_type {
    let new: id = msg![env; this alloc];
    retain(env, value);
    retain(env, property);
    let host_object = env.objc.borrow_mut::<MPMediaPropertyPredicateHostObject>(new);
    host_object.value = value;
    host_object.property = property;
    host_object.comparison_type = comparison_type;
    autorelease(env, new)
}

- (())dealloc {
    let &MPMediaPropertyPredicateHostObject { value, property, .. } = env.objc.borrow(this);
    release(env, value);
    release(env, property);
    env.objc.dealloc_object(this, &mut env.mem);
}

- (id)value {
    env.objc.borrow::<MPMediaPropertyPredicateHostObject>(this).value
}

- (id)property {
    env.objc.borrow::<MPMediaPropertyPredicateHostObject>(this).property
}

- (MPMediaPredicateComparison)comparisonType {
    env.objc.borrow::<MPMediaPropertyPredicateHostObject>(this).comparison_type
}

@end

@implementation MPMediaQuery: NSObject

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::<MPMediaQueryHostObject>::default();
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

+ (id)albumsQuery {
    log_once!("TODO: [MPMediaQuery albumsQuery] (not implemented yet)");
    nil
}

+ (id)artistsQuery {
    log_once!("TODO: [MPMediaQuery artistsQuery] (not implemented yet)");
    nil
}

+ (id)audiobooksQuery {
    log_once!("TODO: [MPMediaQuery audiobooksQuery] (not implemented yet)");
    nil
}

+ (id)compilationsQuery {
    log_once!("TODO: [MPMediaQuery compilationsQuery] (not implemented yet)");
    nil
}

+ (id)composersQuery {
    log_once!("TODO: [MPMediaQuery composersQuery] (not implemented yet)");
    nil
}

+ (id)genresQuery {
    log_once!("TODO: [MPMediaQuery genresQuery] (not implemented yet)");
    nil
}

+ (id)playlistsQuery {
    log_once!("TODO: [MPMediaQuery playlistsQuery] (not implemented yet)");
    nil
}

+ (id)podcastsQuery {
    log_once!("TODO: [MPMediaQuery podcastsQuery] (not implemented yet)");
    nil
}

+ (id)songsQuery {
    log_once!("TODO: [MPMediaQuery songsQuery] (not implemented yet)");
    nil
}

- (())addFilterPredicate:(id)_predicate {
    log_dbg!("TODO: [(MPMediaQuery*){:?} addFilterPredicate:]", this);
}

- (())removeFilterPredicate:(id)_predicate {
    log_dbg!("TODO: [(MPMediaQuery*){:?} removeFilterPredicate:]", this);
}

- (id)collections {
    msg_class![env; NSArray array]
}

- (id)items {
    msg_class![env; NSArray array]
}

- (MPMediaGrouping)groupingType {
    env.objc.borrow::<MPMediaQueryHostObject>(this).grouping_type
}

- (())setGroupingType:(MPMediaGrouping)grouping_type {
    env.objc.borrow_mut::<MPMediaQueryHostObject>(this).grouping_type = grouping_type;
}

@end

};
