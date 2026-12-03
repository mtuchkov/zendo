use super::*;

fn agent(s: &str) -> Item {
    Item::Agent(s.into())
}

// VIEW-6, BUDGET-1: each item has a stamp that a change of it raises; a change of one item leaves
// the stamps of the others as they were.
#[test]
fn a_change_of_an_item_raises_only_its_stamp() {
    let mut items = Items::default();
    items.push(agent("a"));
    items.push(agent("b"));
    let before = items.stamps().to_vec();
    assert!(before[0] != before[1] && before[0] != 0, "{before:?}");
    if let Some(Item::Agent(s)) = items.last_mut() {
        s.push('c');
    }
    assert_eq!(items.stamps()[0], before[0], "the first item did not change");
    assert!(items.stamps()[1] > before[1], "the last item changed");
    assert!(matches!(&items[1], Item::Agent(s) if s == "bc"));
}

// VIEW-6: an item that the test does not take keeps its stamp.
#[test]
fn an_item_that_is_not_taken_keeps_its_stamp() {
    let mut items = Items::default();
    items.push(agent("a"));
    let before = items.stamp(0);
    assert!(items.last_mut_if(|it| matches!(it, Item::User(_))).is_none());
    assert!(items.get_mut_if(0, |it| matches!(it, Item::User(_))).is_none());
    assert_eq!(items.stamp(0), before);
    assert!(items.get_mut_if(0, |it| matches!(it, Item::Agent(_))).is_some());
    assert!(items.stamp(0) > before);
}

// VIEW-6, BUDGET-1: the changes since a stamp name the first item that they changed; an insert
// changes the places of the items after it.
#[test]
fn the_changes_since_a_stamp_name_their_first_item() {
    let mut items = Items::default();
    (0..5).for_each(|i| items.push(agent(&i.to_string())));
    let seen = items.last_change();
    assert_eq!(items.changed_since(seen), None, "nothing changed");
    assert!(items.get_mut(3).is_some());
    assert_eq!(items.changed_since(seen), Some(3));
    items.push(agent("5"));
    assert_eq!(items.changed_since(seen), Some(3));
    let seen = items.last_change();
    items.insert(1, agent("x"));
    assert_eq!(items.changed_since(seen), Some(1));
    assert_eq!(items.len(), 7);
    assert_eq!(items.stamps().len(), 7);
}

// BUDGET-1, VIEW-6: the log of the changes is bounded; a stamp older than the log gets all items as
// changed, also when the change of an early item left the log.
#[test]
fn a_stamp_older_than_the_log_gets_all_items() {
    let mut items = Items::default();
    items.push(agent("a"));
    let seen = items.last_change();
    (0..CHANGES + 1).for_each(|_| assert!(items.last_mut().is_some()));
    assert_eq!(items.changed_since(seen), Some(0));
    assert_eq!(items.changed_since(items.last_change()), None);
    let mut items = Items::default();
    ["a", "b", "c"].into_iter().for_each(|s| items.push(agent(s)));
    let seen = items.last_change();
    assert!(items.get_mut(1).is_some());
    (0..CHANGES).for_each(|i| items.push(agent(&i.to_string())));
    assert!(items.changed_since(seen).is_some_and(|i| i <= 1), "the change of item 1 left the log: {:?}", items.changed_since(seen));
}

// VIEW-6: a change of each item that a test takes raises the stamps of those items only.
#[test]
fn a_change_of_each_item_raises_their_stamps() {
    let mut items = Items::new(7);
    ["a", "b", "c"].into_iter().for_each(|s| items.push(agent(s)));
    let before = items.stamps().to_vec();
    items.change_each(|it| matches!(it, Item::Agent(s) if s != "b"), |it| if let Item::Agent(s) = it { s.push('!') });
    assert!(items.stamps()[0] > before[0] && items.stamps()[2] > before[2]);
    assert_eq!(items.stamps()[1], before[1]);
    assert!(matches!(&items[2], Item::Agent(s) if s == "c!"));
    assert_eq!(items.number(), 7);
}
