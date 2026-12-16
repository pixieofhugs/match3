# Recipe web research (2026-12-13)

How loved cooking/farming games shape their recipe webs and early ingredient economy, and what that means for a
Kitchen where the player holds 3-4 crops at a time. Games picked: Stardew Valley, Breath of the Wild, Spiritfarer,
Disney Dreamlight Valley, Animal Crossing: New Horizons, Hay Day, Little Alchemy 2, Potion Craft.

## Where we are today (meta/src/kitchen.rs, meta/src/xp.rs)

- 12 recipes, exact-match only: "a mix that matches no recipe can't cook".
- 18 ingredients (15 crops + egg, milk, honey). Hubs are already the barn goods: milk and egg are in 5 recipes each,
  honey in 2. Most crops are in exactly one recipe. Dragonfruit, morel and toadstool are in none.
- At level 2 (the Kitchen wakes, no barn yet) the 8 start seeds reach **2 recipes**: dragonfruit bowl (strawberry +
  blueberry) and kale salad (kale + edamame + bok choy, which takes all 3 pots at once). Corn, cherry and peach
  can't be cooked until the hen and cow arrive.

## 1. Making mixing feel generous

- **BotW: category rules and a consolation dish.** Up to five ingredients go in the pot. Recipes are category rules:
  any mushroom makes a Mushroom Skewer, any fruit plus any mushroom makes a Fruit and Mushroom Mix. A food mix that
  fits no rule still makes Dubious Food, which heals a little. Only non-food (wood, ore) makes Rock-Hard Food. You
  almost never get nothing. [Zelda Dungeon: Dubious Food](https://www.zeldadungeon.net/wiki/Dubious_Food),
  [Rock-Hard Food](https://zeldawiki.wiki/wiki/Rock-Hard_Food),
  [Fruit and Mushroom Mix](https://zeldadungeon.net/wiki/Fruit_and_Mushroom_Mix),
  [Mushroom Skewer](https://zelda-archive.fandom.com/wiki/Mushroom_Skewer)
- **Spiritfarer: discovery by mixing, with a named failure.** One or two ingredients per dish. Ingredients belong to
  groups (the wiki sorts veggies into Root, Savoury and Leaf). An invalid pair makes "Questionable Meal", a real item
  in the book. Guides count 93 to 106 dishes.
  [Spiritfarer wiki: List of Veggies](https://spiritfarer.fandom.com/wiki/List_of_Veggies),
  [SuperCheats recipe list](https://www.supercheats.com/spiritfarer-walkthrough-guide/recipe-list-and-cooking-guide),
  [GamingScan](https://www.gamingscan.com/spiritfarer-how-to-cook-for-your-spirits)
- **Dreamlight Valley: "any vegetable" slots and stars.** Crudités is 1 star from any one vegetable. Vegetable Soup
  is any two vegetables (not lettuce). Veggie Pie is any vegetable + wheat + butter. Star count equals ingredient
  count, so a bigger mix is a better dish. Category slots mean whatever just grew is cookable.
  [GameSpot list](https://Gamespot.com/articles/disney-dreamlight-valley-recipes-list/1100-6507171/),
  [Prima: Tasty Veggies](https://primagames.com/tips/how-to-make-tasty-veggies-in-disney-dreamlight-valley)
- **Potion Craft: the mix is a journey, not a lock.** Each ingredient moves the potion along its own path on a fogged
  map. Every mix goes somewhere and shows what is nearby.
  [PC Gamer](https://www.pcgamer.com/potion-craft-has-finally-given-me-a-crafting-system-i-dont-hate)

**Hinting and teaching:**
- **Stardew.** The Queen of Sauce TV show airs a recipe every Sunday, and friends mail you recipes. The
  [recipe data](https://github.com/aftonsteps/stardewdata) gives 34 recipes from TV, 36 from friendship, 8 from
  skills and 1 default (Fried Egg). [Stardew wiki: Cooking](https://stardewvalleywiki.com/Cooking)
- **ACNH.** Catching a fish teaches its recipe ("many cooking DIY recipes can be learned by obtaining fish"). A
  villager cooking can share one. A starter book is for sale.
  [Animal Crossing World](https://animalcrossingworld.com/guides/new-horizons/how-to-cook-food-items-unlock-cooking-recipes)
- **Little Alchemy 2.** A hints button. The official tip says "mixing items with a copy of themselves often works".
  Big tiers (Time) open at 100 items found.
  [Official hints](https://hints.littlealchemy2.com/),
  [Fandom: Elements](https://little-alchemy.fandom.com/wiki/Elements_(Little_Alchemy_2))

## 2. Early-game ingredient design

- **Stardew** starts with **1 recipe** (Fried Egg, one egg) and the stove comes after the first house upgrade.
  [Destructoid](https://www.destructoid.com/?p=999511)
- **ACNH** has 6 crops (wheat, sugarcane, potato, carrot, tomato, pumpkin) and **7 default recipes**. Two of those
  default recipes are intermediates: flour (5 wheat) and sugar (5 sugarcane). Flour and sugar then feed most dishes.
  [Shacknews](https://shacknews.com/article/127551/all-cooking-diy-recipes-animal-crossing-new-horizons)
- **Hay Day** starts with one tight loop: wheat feeds the bakery (bread = 3 wheat). Wheat + corn makes chicken feed,
  and feed makes eggs. Cookies (egg + wheat + brown sugar) follow at level 10. Wheat is the hub of every early chain.
  [GameSkinny: Bakery](https://www.gameskinny.com/tips/hay-day-guides-the-bakery/),
  [Hay Day wiki: Chicken](https://hayday.fandom.com/wiki/Chicken)
- **Little Alchemy 2** starts with 4 elements. Self-combinations (water + water) make most early pairs land.

**Hub ingredients in numbers (Stardew, 80 recipes, from the game's data):** there are 87 distinct ingredients, so about
**0.9 recipes per ingredient** overall. A few hubs carry the web: wheat flour is in 20 recipes, sugar 18, any milk 12,
oil 10, tomato 8, any egg 8. The four biggest hubs are pantry staples you buy or get from animals, not crops. Most
crops appear in 1-2 recipes. Recipe sizes: 11 take 1 ingredient, 25 take 2, 36 take 3, and 8 take 4.

## 3. Scaling

- **Stardew.** About 1 recipe per ingredient. Hubs let each new crop add about 1-2 recipes, since the crop + flour/
  milk/egg forms come almost for free. 81 recipes in 1.6.
  [BisectHosting guide](https://www.bisecthosting.com/it-it/blog/stardew-valley-cooking-guide-how-to-cook-ingredients-recipes-effects-food-buffs)
- **ACNH.** 110 recipes (55 savory, 55 sweet) from 6 crops plus fish and foraging. Recipes outnumber crops about 18
  to 1, because two intermediates (flour, sugar) multiply everything.
- **Little Alchemy 2.** About 720 items from 4 starting elements. Each new item combines with everything already
  found, so recipes grow roughly with the square of items found.
- **BotW.** About 100+ named dishes (counts vary with how effect variants are counted) from a handful of category
  rules × 5 slots × effect modifiers. Each new ingredient joins rules that already exist, so it is cookable right away.

Rule of thumb: **a new ingredient should open 2-4 recipes at once**, mostly by pairing with hubs already in the
pantry. Today most of our crops open exactly one.

## 4. Numbers at a glance

| Game | Recipes | Start | Slots | Unmatched mix |
|---|---|---|---|---|
| Stardew | 80-81 | 1 (Fried Egg) | 1-4 | can't cook |
| ACNH | 110 | 7 default | fixed | can't cook |
| Spiritfarer | 93-106 | a few | 1-2 | Questionable Meal |
| BotW | ~100+ | any food | 1-5 | Dubious Food |
| Dreamlight | 100s | 1-star "any veg" | 1-5 | n/a (category slots) |
| Little Alchemy 2 | ~720 | 4 elements | 2 | nothing |

## Design principles for a 3-4 pot recipe web

1. **Every single crop cooks on its own.** Add a 1-ingredient snack per crop (Stardew has 11 of these, Dreamlight's
   Crudités is the model): "roasted kale", "corn on the cob". Any harvest is then a dish, and the Kitchen is never
   dead at level 2.
2. **Category slots for the generic recipes.** Add "any fruit + any fruit = fruit salad", "any veg + any veg =
   veggie soup", "any mushroom = sautéed mushrooms". Keep the named exact recipes as the rarer, prettier finds. With 3
   pots, most of what she holds then cooks into something.
3. **Unmatched mixes still make a dish.** Copy Spiritfarer's Questionable Meal or BotW's Dubious Food: a cute
   "mystery stew" that counts as a snack and maybe hints at the nearest real recipe ("needs something sweet...").
   Trying a mix should never be a refusal, which fits pillar 4.
4. **Barn goods are the hubs, and give one early.** Egg, milk and honey already play Stardew's flour/sugar role.
   Each crop should pair with at least one hub (crop + milk, crop + egg, crop + honey) so new crops add 2-3 recipes.
   Hubs arrive at level 3+, though, after the Kitchen wakes, so either wake the hen with the Kitchen or make the
   level-2 recipes crop-only.
5. **Early seeds come in pairs that cook.** Start seeds should fill 2 pots as a 2-crop recipe and leave the third pot
   free for a solo snack. Avoid 3-crop recipes before the fourth pot (kale salad uses the whole garden). Aim for 5+
   recipes reachable at level 2 from the 8 start seeds alone; today there are 2.
6. **Each crop opens 2-4 recipes.** Check this with a test the way `a_recipe_is_cookable_the_level_the_kitchen_wakes`
   does. Every seed species should be in at least one recipe (dragonfruit, morel and toadstool are in none).
7. **Teach through the thing she already got.** Do it the ACNH fish way: the first harvest of a crop reveals one of
   its recipes in the book as a silhouette with one ingredient shown. Bumbleina can hint the next one (the Queen of
   Sauce role) without a text wall (tutorial-less-text). Leave the rest to experiments.
8. **Bigger mixes are better, not required.** Star count follows ingredient count, as in Dreamlight (our
   SNACK/DISH2/DISH3 minutes already point this way). A 3-ingredient dish should pay more, and it should not be the
   only way to cook.
