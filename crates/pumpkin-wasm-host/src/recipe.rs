use super::AccessorExt;
use crate::pumpkin::plugin::recipe::HostRecipeManagerWithStore;

use crate::pumpkin::plugin::recipe::{
    CookingRecipe as WitCookingRecipe, CookingType as WitCookingType,
    CraftingRecipe as WitCraftingRecipe, Host as RecipeHost, HostRecipeManager,
    Ingredient as WitIngredient, RecipeCategory as WitRecipeCategory,
    RecipeManager as WitRecipeManager, ShapedRecipe as WitShapedRecipe,
    ShapelessRecipe as WitShapelessRecipe,
};
use crate::state::PluginHostState;
use pumpkin_data::item_stack::ItemStack;
use pumpkin_data::recipes::RecipeCategoryTypes;
use pumpkin_protocol::codec::recipe::{
    DynamicRecipe, OwnedCookingRecipe, OwnedCookingRecipeType, OwnedCraftingRecipe,
    OwnedRecipeIngredient, OwnedRecipeResult,
};
use wasmtime::component::{Accessor, HasSelf, Resource};

impl RecipeHost for PluginHostState {}

impl HostRecipeManager for PluginHostState {
    fn drop(&mut self, rep: Resource<WitRecipeManager>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostRecipeManagerWithStore<PluginHostState> for HasSelf<PluginHostState> {
    async fn register_shaped(
        accessor: &Accessor<PluginHostState, Self>,
        _res: Resource<WitRecipeManager>,
        id: String,
        recipe: WitShapedRecipe,
    ) -> wasmtime::Result<()> {
        let result_stack = accessor.take_res(recipe.output)?;
        let result_stack = result_stack.lock().await;

        let category = recipe
            .category
            .map_or(RecipeCategoryTypes::Misc, to_data_category);

        let owned_recipe = OwnedCraftingRecipe::Shaped {
            recipe_id: Some(id),
            category,
            group: recipe.group,
            show_notification: recipe.show_notification.unwrap_or(true),
            key: recipe
                .key
                .into_iter()
                .map(|(k, ing)| (k.chars().next().unwrap_or(' '), to_owned_ingredient(ing)))
                .collect(),
            pattern: recipe.pattern,
            result: OwnedRecipeResult {
                item_id: result_stack.item.registry_key.to_string(),
                count: result_stack.item_count,
                stack: Some(result_stack.clone()),
            },
        };

        let server = accessor.server()?;
        server
            .recipe_manager
            .add_recipe(DynamicRecipe::Crafting(owned_recipe));
        Ok(())
    }

    async fn register_shapeless(
        accessor: &Accessor<PluginHostState, Self>,
        _res: Resource<WitRecipeManager>,
        id: String,
        recipe: WitShapelessRecipe,
    ) -> wasmtime::Result<()> {
        let result_stack = accessor.take_res(recipe.output)?;
        let result_stack = result_stack.lock().await;

        let category = recipe
            .category
            .map_or(RecipeCategoryTypes::Misc, to_data_category);

        let owned_recipe = OwnedCraftingRecipe::Shapeless {
            recipe_id: Some(id),
            category,
            group: recipe.group,
            ingredients: recipe
                .ingredients
                .into_iter()
                .map(to_owned_ingredient)
                .collect(),
            result: OwnedRecipeResult {
                item_id: result_stack.item.registry_key.to_string(),
                count: result_stack.item_count,
                stack: Some(result_stack.clone()),
            },
        };

        let server = accessor.server()?;
        server
            .recipe_manager
            .add_recipe(DynamicRecipe::Crafting(owned_recipe));
        Ok(())
    }

    async fn register_cooking(
        accessor: &Accessor<PluginHostState, Self>,
        _res: Resource<WitRecipeManager>,
        id: String,
        station_type: WitCookingType,
        recipe: WitCookingRecipe,
    ) -> wasmtime::Result<()> {
        let result_stack = accessor.take_res(recipe.output)?;
        let result_stack = result_stack.lock().await;

        let category = recipe
            .category
            .map_or(RecipeCategoryTypes::Misc, to_data_category);

        let owned_cooking = OwnedCookingRecipe {
            recipe_id: id,
            category,
            group: recipe.group,
            ingredient: to_owned_ingredient(recipe.ingredient),
            cooking_time: recipe.cooking_time as i32,
            experience: recipe.experience,
            result: OwnedRecipeResult {
                item_id: result_stack.item.registry_key.to_string(),
                count: result_stack.item_count,
                stack: Some(result_stack.clone()),
            },
        };

        let dynamic_recipe = match station_type {
            WitCookingType::Smelting => {
                DynamicRecipe::Cooking(OwnedCookingRecipeType::Smelting(owned_cooking))
            }
            WitCookingType::Blasting => {
                DynamicRecipe::Cooking(OwnedCookingRecipeType::Blasting(owned_cooking))
            }
            WitCookingType::Smoking => {
                DynamicRecipe::Cooking(OwnedCookingRecipeType::Smoking(owned_cooking))
            }
            WitCookingType::Campfire => {
                DynamicRecipe::Cooking(OwnedCookingRecipeType::CampfireCooking(owned_cooking))
            }
        };

        let server = accessor.server()?;
        server.recipe_manager.add_recipe(dynamic_recipe);
        Ok(())
    }

    async fn register_crafting(
        accessor: &Accessor<PluginHostState, Self>,
        _res: Resource<WitRecipeManager>,
        id: String,
        recipe: WitCraftingRecipe,
    ) -> wasmtime::Result<()> {
        let output = accessor.take_res(recipe.output)?.lock().await.clone();
        let mut cells = Vec::with_capacity(recipe.ingredients.len());
        for choice in recipe.ingredients {
            let mut stacks = Vec::with_capacity(choice.stacks.len());
            for stack in choice.stacks {
                stacks.push(accessor.take_res(stack)?.lock().await.clone());
            }
            cells.push(to_owned_choice(stacks, choice.exact));
        }
        if let Some(recipe) = to_owned_crafting(id.clone(), recipe.width as usize, cells, output) {
            accessor
                .server()?
                .recipe_manager
                .set_plugin_recipe(id, DynamicRecipe::Crafting(recipe));
        }
        Ok(())
    }

    async fn unregister_crafting(
        accessor: &Accessor<PluginHostState, Self>,
        _res: Resource<WitRecipeManager>,
        id: String,
    ) -> wasmtime::Result<bool> {
        Ok(accessor.server()?.recipe_manager.remove_plugin_recipe(&id))
    }
}

fn to_owned_choice(stacks: Vec<ItemStack>, exact: bool) -> Option<OwnedRecipeIngredient> {
    if stacks.is_empty() {
        None
    } else if exact {
        Some(OwnedRecipeIngredient::Exact(stacks))
    } else {
        Some(OwnedRecipeIngredient::OneOf(
            stacks
                .iter()
                .map(|stack| format!("minecraft:{}", stack.item.registry_key))
                .collect(),
        ))
    }
}

/// Empty rows and columns at the edges are cut off, as the recipe may be laid anywhere in the grid.
fn to_owned_crafting(
    id: String,
    width: usize,
    cells: Vec<Option<OwnedRecipeIngredient>>,
    output: ItemStack,
) -> Option<OwnedCraftingRecipe> {
    let result = OwnedRecipeResult {
        item_id: format!("minecraft:{}", output.item.registry_key),
        count: output.item_count,
        stack: Some(output),
    };
    let category = RecipeCategoryTypes::Misc;
    if width == 0 {
        let mut ingredients: Vec<_> = cells.into_iter().flatten().collect();
        // Matching is greedy: the pickiest ingredients have to choose first.
        ingredients.sort_by_key(|i| match i {
            OwnedRecipeIngredient::Exact(stacks) => (0, stacks.len()),
            OwnedRecipeIngredient::Simple(_) => (1, 1),
            OwnedRecipeIngredient::OneOf(ids) => (1, ids.len()),
            OwnedRecipeIngredient::Tagged(_) => (2, 0),
        });
        return (!ingredients.is_empty()).then_some(OwnedCraftingRecipe::Shapeless {
            recipe_id: Some(id),
            category,
            group: None,
            ingredients,
            result,
        });
    }
    if !cells.len().is_multiple_of(width) {
        return None;
    }
    let filled = || (0..cells.len()).filter(|&i| cells[i].is_some());
    let (left, right) = (
        filled().map(|i| i % width).min()?,
        filled().map(|i| i % width).max()?,
    );
    let (top, bottom) = (
        filled().map(|i| i / width).min()?,
        filled().map(|i| i / width).max()?,
    );
    let mut key = Vec::new();
    let mut pattern = Vec::new();
    for y in top..=bottom {
        let mut row = String::new();
        for x in left..=right {
            if let Some(ingredient) = &cells[y * width + x] {
                let symbol = char::from(b'a' + u8::try_from(key.len()).ok().filter(|n| *n < 26)?);
                key.push((symbol, ingredient.clone()));
                row.push(symbol);
            } else {
                row.push(' ');
            }
        }
        pattern.push(row);
    }
    Some(OwnedCraftingRecipe::Shaped {
        recipe_id: Some(id),
        category,
        group: None,
        show_notification: false,
        key,
        pattern,
        result,
    })
}

const fn to_data_category(cat: WitRecipeCategory) -> RecipeCategoryTypes {
    match cat {
        WitRecipeCategory::Building => RecipeCategoryTypes::Building,
        WitRecipeCategory::Redstone => RecipeCategoryTypes::Restone,
        WitRecipeCategory::Equipment => RecipeCategoryTypes::Equipment,
        WitRecipeCategory::Misc => RecipeCategoryTypes::Misc,
        WitRecipeCategory::Food => RecipeCategoryTypes::Food,
        WitRecipeCategory::Blocks => RecipeCategoryTypes::Blocks,
    }
}

fn to_owned_ingredient(ing: WitIngredient) -> OwnedRecipeIngredient {
    match ing {
        WitIngredient::Item(id) => OwnedRecipeIngredient::Simple(id),
        WitIngredient::Tag(tag) => OwnedRecipeIngredient::Tagged(tag),
        WitIngredient::OneOf(items) => OwnedRecipeIngredient::OneOf(items),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpkin_core::server::RecipeManager;
    use std::sync::Arc;

    #[test]
    fn guest_drop_releases_recipe_manager_resource() {
        let mut state = PluginHostState::new();
        let manager = Arc::new(RecipeManager::new());
        let weak_manager = Arc::downgrade(&manager);
        let resource = state
            .add::<WitRecipeManager>(manager)
            .expect("insert recipe manager resource");
        let rep = resource.rep();

        HostRecipeManager::drop(&mut state, resource).expect("drop recipe manager resource");

        assert!(weak_manager.upgrade().is_none());
        assert!(
            state
                .get(&Resource::<WitRecipeManager>::new_borrow(rep))
                .is_err()
        );
    }

    #[test]
    fn plugin_recipe_matches_exact_stacks_and_keeps_components() {
        use pumpkin_data::data_component_impl::CustomNameImpl;
        use pumpkin_data::item::Item;
        use pumpkin_inventory::crafting::crafting_inventory::CraftingInventory;
        use pumpkin_inventory::crafting::crafting_screen_handler::match_crafting_recipe;
        use pumpkin_inventory::inventory::Inventory;
        use pumpkin_util::text::TextComponent;

        let named = |item, name: &str| {
            let mut stack = ItemStack::new(1, item);
            stack.set_data_component(CustomNameImpl {
                name: TextComponent::text(name.to_string()),
            });
            stack
        };
        let core = named(&Item::DIAMOND, "Core");
        let output = named(&Item::DIAMOND_PICKAXE, "Super");
        // A 3x3 shape with an empty left column and bottom row.
        let mut cells = vec![None; 9];
        cells[1] = to_owned_choice(vec![core.clone()], true);
        cells[5] = to_owned_choice(vec![ItemStack::new(1, &Item::STICK)], false);
        let recipe = to_owned_crafting("test:pick".into(), 3, cells, output.clone())
            .expect("a recipe with ingredients");
        let manager = RecipeManager::new();
        manager.set_plugin_recipe("test:pick".into(), DynamicRecipe::Crafting(recipe));

        let grid = CraftingInventory::new(3, 3);
        // Mirrored, as vanilla allows.
        grid.set_stack(4, core.clone());
        grid.set_stack(6, ItemStack::new(1, &Item::STICK));
        assert!(match_crafting_recipe(&grid, Some(&manager)).is_some());
        grid.set_stack(4, ItemStack::EMPTY.clone());
        grid.set_stack(6, ItemStack::EMPTY.clone());

        grid.set_stack(3, core);
        grid.set_stack(7, ItemStack::new(1, &Item::STICK));
        let made = match_crafting_recipe(&grid, Some(&manager)).expect("the recipe matches");
        assert!(made.to_item_stack().are_items_and_components_equal(&output));

        grid.set_stack(3, ItemStack::new(1, &Item::DIAMOND));
        assert!(match_crafting_recipe(&grid, Some(&manager)).is_none());

        // Shapeless: the choice of two must leave the stone to the ingredient that takes nothing else.
        let choice = |items: &[&'static Item]| {
            to_owned_choice(items.iter().map(|i| ItemStack::new(1, i)).collect(), false)
        };
        let cells = vec![
            choice(&[&Item::STONE, &Item::DIRT]),
            choice(&[&Item::STONE]),
        ];
        let recipe = to_owned_crafting("test:mix".into(), 0, cells, output)
            .expect("a recipe with ingredients");
        manager.set_plugin_recipe("test:mix".into(), DynamicRecipe::Crafting(recipe));
        grid.set_stack(3, ItemStack::new(1, &Item::STONE));
        grid.set_stack(7, ItemStack::new(1, &Item::DIRT));
        assert!(match_crafting_recipe(&grid, Some(&manager)).is_some());

        assert!(manager.remove_plugin_recipe("test:mix"));
        assert!(manager.remove_plugin_recipe("test:pick"));
        assert!(manager.get_dynamic_recipes_internal().is_empty());
    }
}
