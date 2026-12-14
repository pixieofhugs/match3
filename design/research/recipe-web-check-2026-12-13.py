#!/usr/bin/env python3
"""Checks a proposed recipe web: each ingredient, from the level it opens, sits in >= 2 dishes cookable at that level."""
import itertools, random

OPENS = {  # ingredient -> player level it can first drop / arrive (curve A, #855)
    "strawberry": 1, "blueberry": 1, "corn": 1, "kale": 1,
    "edamame": 2, "bok choy": 2,
    "egg": 3, "tomato": 3, "pumpkin": 3,
    "milk": 4, "cherry": 4, "peach": 4,
    "honey": 5, "watermelon": 5,
    "button": 6, "enoki": 6, "chanterelle": 6, "morel": 6,
    "dragonfruit": 7, "toadstool": 9, "glowcap": 10,
}
OLD = {"pumpkin soup", "corn chowder", "omelette", "pancakes", "shortcake", "peach tart", "kale salad",
       "mushroom stew", "noodle bowl", "glowcap jelly", "dragonfruit bowl", "punch"}
DISHES = {
    "kale chips": ["kale"], "sweet corn": ["corn"],
    "berry bowl": ["strawberry", "blueberry"], "corn muffins": ["corn", "blueberry"],
    "strawberry kale salad": ["kale", "strawberry"], "garden fritters": ["corn", "kale"],
    "salted edamame": ["edamame"], "kale salad": ["kale", "edamame", "bok choy"],
    "stir-fry": ["bok choy", "corn"], "succotash": ["edamame", "corn"], "green soup": ["bok choy", "kale"],
    "omelette": ["egg", "tomato"], "corn pudding": ["corn", "egg"], "roasted pumpkin": ["pumpkin"],
    "pumpkin bread": ["pumpkin", "egg"], "tomato salad": ["tomato", "kale"], "egg fried greens": ["egg", "bok choy"],
    "pumpkin soup": ["pumpkin", "milk"], "corn chowder": ["corn", "milk"], "pancakes": ["egg", "milk", "cherry"],
    "shortcake": ["strawberry", "egg", "milk"], "berry milkshake": ["blueberry", "milk"],
    "cherry crumble": ["cherry", "corn"], "peach yogurt": ["peach", "milk"], "peach crumble": ["peach", "corn"],
    "peach tart": ["peach", "egg", "honey"], "punch": ["watermelon"], "honey cornbread": ["corn", "honey"],
    "melon berry cup": ["watermelon", "blueberry"],
    "mushroom stew": ["button", "chanterelle", "milk"], "noodle bowl": ["bok choy", "enoki", "egg"],
    "mushroom omelette": ["button", "egg"], "spicy enoki": ["enoki", "tomato"], "creamy morels": ["morel", "milk"],
    "chanterelle scramble": ["chanterelle", "egg"], "autumn roast": ["morel", "pumpkin"],
    "dragonfruit bowl": ["dragonfruit", "strawberry", "blueberry"], "dragon smoothie": ["dragonfruit", "milk"],
    "toadstool candy": ["toadstool", "honey"], "toadstool tart": ["toadstool", "egg", "milk"],
    "glowcap jelly": ["glowcap", "honey"], "starlight pie": ["glowcap", "blueberry", "egg"],
}

def lvl(d):
    return max(OPENS[i] for i in DISHES[d])

bad = 0
for ing, at in OPENS.items():
    uses = [d for d in DISHES if ing in DISHES[d] and lvl(d) == at]
    if len(uses) < 2:
        print(f"WEAK {ing} (lv {at}): {uses}"); bad += 1
print(f"{len(DISHES)} dishes ({len(OLD & DISHES.keys())}/12 old kept, art exists), {len(OPENS)} ingredients")
for L in range(1, 11):
    n = sum(lvl(d) <= L for d in DISHES)
    print(f"lv {L}: {n} dishes cookable")
assert OLD <= DISHES.keys(), OLD - DISHES.keys()

# the first 3 pots: chance a random fill from the lv-1 pool (uniform) cooks something, today vs proposed
TODAY = {"kale salad": ["kale", "edamame", "bok choy"], "dragonfruit bowl": ["strawberry", "blueberry"]}
def p_cook(pool, dishes, trials=20000):
    hit = 0
    for _ in range(trials):
        held = [random.choice(pool) for _ in range(3)]
        hit += any(all(held.count(i) >= d.count(i) for i in d) for d in dishes.values())
    return hit / trials
today_pool = ["kale", "corn", "edamame", "bok choy", "strawberry", "blueberry", "cherry", "peach"]
new_pool = [i for i, a in OPENS.items() if a <= 2 and i not in ("egg", "milk", "honey")]
print(f"3 random crops cook a dish at the Kitchen's opening: today {p_cook(today_pool, TODAY):.0%}, proposed {p_cook(new_pool, {d: v for d, v in DISHES.items() if lvl(d) <= 2}):.0%}")
print("WEAK count", bad)
