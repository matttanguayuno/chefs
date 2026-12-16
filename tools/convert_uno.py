"""Convert Uno Chefs' AppData JSON into assets/data/chefs.json, the catalogue the app embeds.

Run: python3 tools/convert_uno.py <path to uno.chefs checkout>

Ids become small numbers in file order (recipes, users and cookbooks from 1), so the app keeps
the order Uno's API serves them in: trending is the first 10 recipes, popular the first 15.
Images become their file stem ("avocado_toast"); tools/convert_assets.py makes the files.
"""
import json, os, sys

root = os.path.join(sys.argv[1], "AppData")
load = lambda name: json.load(open(os.path.join(root, name), encoding="utf-8-sig"))
stem = lambda url: os.path.splitext(os.path.basename(url))[0] if url else None

recipes, users, categories = load("Recipes.json"), load("Users.json"), load("categories.json")
notifications, cookbooks = load("Notifications.json"), load("Cookbooks.json")
saved_recipes, saved_cookbooks = load("SavedRecipes.json"), load("SavedCookbooks.json")

user_id = {u["Id"]: i + 1 for i, u in enumerate(users)}
recipe_id = {r["Id"]: i + 1 for i, r in enumerate(recipes)}
ticks = lambda t: (t["ticks"] if isinstance(t, dict) else 0) // 10_000_000  # 100 ns ticks to seconds

out_users = [{
    "id": user_id[u["Id"]], "name": u["FullName"], "description": u["Description"], "email": u["Email"],
    "phone": u["PhoneNumber"], "followers": u["Followers"], "following": u["Following"],
    "recipes": u["Recipes"], "image": stem(u["UrlProfileImage"]),
} for u in users]

out_categories = [{
    "id": c["Id"], "name": c["Name"], "color": c["Color"], "icon": stem(c["UrlIcon"]),
} for c in categories]

def review(r):
    return {
        "author": user_id[r["CreatedBy"]], "name": r["PublisherName"], "image": stem(r["UrlAuthorImage"]),
        "date": r["Date"][:10], "text": r["Description"],
        "likes": [user_id[x] for x in r["Likes"]], "dislikes": [user_id[x] for x in r["Dislikes"]],
    }

out_recipes = [{
    "id": recipe_id[r["Id"]], "name": r["Name"], "author": user_id[r["UserId"]],
    "category": r["Category"]["Id"], "seconds": ticks(r["CookTime"]), "difficulty": r["Difficulty"],
    "serves": r["Serves"], "calories": r["Calories"], "details": r["Details"], "date": r["Date"][:10],
    "image": stem(r["ImageUrl"]),
    "ingredients": [{"name": i["Name"], "quantity": i["Quantity"]} for i in r["Ingredients"]],
    "steps": [{"number": s["Number"], "name": s["Name"], "description": s["Description"],
               "seconds": ticks(s["CookTime"]), "cookware": s["Cookware"], "ingredients": s["Ingredients"]}
              for s in r["Steps"]],
    "reviews": [review(x) for x in r["Reviews"]],
} for r in recipes]

# A cookbook holds its recipes by value in Uno's file; keep those that are in the catalogue.
out_cookbooks = []
for i, c in enumerate(cookbooks):
    if c["Id"] not in saved_cookbooks:
        continue
    out_cookbooks.append({
        "id": i + 1, "name": c["Name"], "owner": user_id[c["UserId"]],
        "recipes": [recipe_id[r["Id"]] for r in c["Recipes"] if r["Id"] in recipe_id],
    })

out = {
    "users": out_users, "categories": out_categories, "recipes": out_recipes,
    "notifications": [{"title": n["Title"], "description": n["Description"], "read": n["IsRead"],
                       "date": n["Date"][:10]} for n in notifications],
    "cookbooks": out_cookbooks,
    "favourites": [recipe_id[x] for x in saved_recipes if x in recipe_id],
    "current_user": 1,
}
path = os.path.join(os.path.dirname(__file__), "..", "assets", "data", "chefs.json")
with open(path, "w", encoding="utf-8") as f:
    json.dump(out, f, ensure_ascii=False, indent=1)
missing = [x for x in saved_recipes if x not in recipe_id]
print(f"{len(out_recipes)} recipes, {len(out_users)} users, {len(out_cookbooks)} cookbooks, "
      f"{len(out['favourites'])} favourites ({len(missing)} saved ids not in the catalogue)")
