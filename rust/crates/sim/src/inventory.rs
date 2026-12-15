//! Inventories carried by every living creature.
//!
//! The simulation owns item stacks and transfer rules; visuals only read the
//! current contents. Stealing and looting share one proximity action: a live
//! creature can be pickpocketed, while a dead creature's belongings are taken
//! from its corpse.

use serde::{Deserialize, Serialize};

/// How close the player must be to steal from or loot a creature.
pub const STEAL_RADIUS: f32 = 72.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    Coin,
    Torch,
    Poison,
}

impl ItemKind {
    /// ASCII label for the HUD and prompts.
    pub fn label(self) -> &'static str {
        match self {
            ItemKind::Coin => "coin",
            ItemKind::Torch => "torch",
            ItemKind::Poison => "poison",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub kind: ItemKind,
    pub count: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    items: Vec<ItemStack>,
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_item(kind: ItemKind, count: u32) -> Self {
        let mut inventory = Self::new();
        inventory.add(kind, count);
        inventory
    }

    /// Add `count` items, stacking with an existing stack of the same kind.
    pub fn add(&mut self, kind: ItemKind, count: u32) {
        if count == 0 {
            return;
        }
        if let Some(stack) = self.items.iter_mut().find(|stack| stack.kind == kind) {
            stack.count = stack.count.saturating_add(count);
        } else {
            self.items.push(ItemStack { kind, count });
        }
    }

    pub fn add_one(&mut self, kind: ItemKind) {
        self.add(kind, 1);
    }

    pub fn count(&self, kind: ItemKind) -> u32 {
        self.items
            .iter()
            .find(|stack| stack.kind == kind)
            .map_or(0, |stack| stack.count)
    }

    pub fn contains(&self, kind: ItemKind) -> bool {
        self.count(kind) > 0
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn items(&self) -> &[ItemStack] {
        &self.items
    }

    pub fn first_kind(&self) -> Option<ItemKind> {
        self.items.first().map(|stack| stack.kind)
    }

    pub fn total_count(&self) -> u32 {
        self.items.iter().map(|stack| stack.count).sum()
    }

    /// Remove one item from the first non-empty stack.
    pub fn take_one(&mut self) -> Option<ItemKind> {
        let stack = self.items.first_mut()?;
        let kind = stack.kind;
        stack.count -= 1;
        if stack.count == 0 {
            self.items.remove(0);
        }
        Some(kind)
    }

    /// Short ASCII summary for the HUD.
    pub fn summary(&self) -> String {
        if self.items.is_empty() {
            return "empty".to_string();
        }
        self.items
            .iter()
            .map(|stack| format!("{} x{}", stack.kind.label(), stack.count))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_stack_and_take_one_at_a_time() {
        let mut inventory = Inventory::new();
        assert!(inventory.is_empty());

        inventory.add_one(ItemKind::Coin);
        inventory.add_one(ItemKind::Coin);
        inventory.add_one(ItemKind::Torch);
        assert_eq!(inventory.count(ItemKind::Coin), 2);
        assert_eq!(inventory.count(ItemKind::Torch), 1);
        assert_eq!(inventory.total_count(), 3);

        assert_eq!(inventory.take_one(), Some(ItemKind::Coin));
        assert_eq!(inventory.count(ItemKind::Coin), 1);
        assert_eq!(inventory.take_one(), Some(ItemKind::Coin));
        assert_eq!(inventory.take_one(), Some(ItemKind::Torch));
        assert!(inventory.is_empty());
        assert_eq!(inventory.take_one(), None);
    }

    #[test]
    fn summary_lists_stacks() {
        let mut inventory = Inventory::with_item(ItemKind::Poison, 1);
        assert_eq!(inventory.summary(), "poison x1");
        inventory.add_one(ItemKind::Coin);
        assert_eq!(inventory.summary(), "poison x1, coin x1");
        assert_eq!(Inventory::new().summary(), "empty");
    }
}
