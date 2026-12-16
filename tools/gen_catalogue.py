import json, sys
cats = [
 (1,"Breakfast","#E0A526"),(2,"Soups","#C8553D"),(3,"Salads","#5C9E5A"),(4,"Mains","#1F5C4A"),
 (5,"Pasta & Grains","#D98E3F"),(6,"Baking","#A8743F"),(7,"Desserts","#9B2F55"),(8,"Drinks","#3C7FA8"),
]
users = [
 (1,"Robin Ashby","Home cook, weekday dinners and slow Sundays","robin@ladle.example","",312,87),
 (2,"Mara Okafor","West African flavours, big pots, bigger tables","mara@ladle.example","",2840,190),
 (3,"Theo Lindqvist","Bread, buns and anything with cardamom","theo@ladle.example","",1975,233),
 (4,"Priya Raman","Quick vegetarian food that still feels like a treat","priya@ladle.example","",3410,145),
 (5,"Jules Moreau","Bistro classics, done properly","jules@ladle.example","",1622,98),
 (6,"Ana Ferreira","Soups and stews, all year","ana@ladle.example","",905,61),
 (7,"Kenji Arai","Noodles, rice, and things in bowls","kenji@ladle.example","",2210,302),
 (8,"Sol Navarro","Desserts with less sugar and more fruit","sol@ladle.example","",1340,120),
]
# location for map: x,y in 0..1 and distance km
places = {2:(0.22,0.35,1.2),3:(0.68,0.28,2.8),4:(0.40,0.62,0.6),5:(0.80,0.70,3.9),6:(0.15,0.78,4.4),7:(0.58,0.45,1.7),8:(0.33,0.18,2.1)}
R = []
def r(name,cat,author,mins,diff,serves,kcal,date,colors,ingredients,steps,nut,trending=False,popular=0,reviews=()):
    R.append(dict(id=len(R)+1,name=name,category=cat,author=author,minutes=mins,difficulty=diff,serves=serves,
      calories=kcal,date=date,colors=colors,trending=trending,popularity=popular,
      ingredients=[dict(name=n,quantity=q) for n,q in ingredients],
      steps=[dict(title=t,description=d,minutes=m,cookware=cw,ingredients=ing) for t,d,m,cw,ing in steps],
      nutrition=dict(protein=nut[0],carbs=nut[1],fat=nut[2]),
      reviews=[dict(author=a,days_ago=da,text=tx,likes=[u for u in l if u!=1],dislikes=[u for u in dl if u!=1]) for a,da,tx,l,dl in reviews]))

r("Green Shakshuka",1,4,25,0,2,380,"2026-11-30",["#4F8A3C","#F2C94C","#E9E4D4"],
 [("Eggs","4"),("Spinach","200 g"),("Leek","1"),("Feta","80 g"),("Green chilli","1"),("Cumin","1 tsp"),("Olive oil","2 tbsp")],
 [("Soften the leek","Slice the leek thin and cook it in the oil over medium heat until soft and sweet, about 6 minutes.",6,["Skillet"],["Leek","Olive oil"]),
  ("Wilt the greens","Add cumin and chilli for a minute, then the spinach a handful at a time until it collapses.",4,["Skillet","Spatula"],["Spinach","Cumin","Green chilli"]),
  ("Cook the eggs","Make four wells, crack in the eggs, cover and cook until the whites set, 6 to 8 minutes. Crumble the feta over.",8,["Skillet","Lid"],["Eggs","Feta"])],
 (22,14,26),True,88,
 [(2,1,"Made it twice this week. The leek is the secret.",[3,5,7],[]),(5,9,"Added a spoon of yoghurt on top, lovely.",[4],[1])])
r("Cardamom Overnight Oats",1,3,10,0,1,320,"2026-12-10",["#D9C3A0","#7A5C3E","#B23A48"],
 [("Rolled oats","60 g"),("Milk","150 ml"),("Yoghurt","3 tbsp"),("Cardamom","2 pods"),("Honey","1 tsp"),("Raspberries","a handful")],
 [("Mix","Crush the cardamom seeds and stir them into the oats, milk, yoghurt and honey.",3,["Jar","Spoon"],["Rolled oats","Milk","Yoghurt","Cardamom","Honey"]),
  ("Rest","Cover and leave in the fridge overnight, or at least four hours.",5,["Jar"],[]),
  ("Finish","Loosen with a splash of milk and top with the raspberries.",2,["Spoon"],["Raspberries"])],
 (12,48,8),False,40)
r("Buttermilk Pancakes",1,5,30,1,4,450,"2026-10-02",["#E3A857","#6B3E1F","#F4EAD5"],
 [("Flour","250 g"),("Buttermilk","350 ml"),("Eggs","2"),("Butter","40 g"),("Baking powder","2 tsp"),("Sugar","1 tbsp"),("Salt","a pinch")],
 [("Dry mix","Whisk the flour, baking powder, sugar and salt in a large bowl.",3,["Bowl","Whisk"],["Flour","Baking powder","Sugar","Salt"]),
  ("Wet mix","Melt the butter. Beat it with the buttermilk and eggs, then fold into the dry mix. A few lumps are fine.",5,["Bowl","Whisk"],["Buttermilk","Eggs","Butter"]),
  ("Fry","Cook ladlefuls on a medium pan until bubbles break the surface, flip, and cook one more minute.",20,["Frying pan","Ladle","Spatula"],[])],
 (11,58,16),True,95,
 [(1,3,"Fluffiest I've managed. Don't overmix!",[2,4],[]),(8,20,"Good base. I halved the sugar.",[],[])])
r("Roasted Tomato Soup",2,6,50,0,4,210,"2026-11-12",["#C8553D","#F2A65A","#FFF1E0"],
 [("Tomatoes","1 kg"),("Red onion","1"),("Garlic","4 cloves"),("Stock","500 ml"),("Basil","a bunch"),("Olive oil","3 tbsp")],
 [("Roast","Halve the tomatoes and onion, add the garlic, oil and salt, and roast at 200 °C for 35 minutes.",35,["Roasting tray","Oven"],["Tomatoes","Red onion","Garlic","Olive oil"]),
  ("Blend","Tip everything into a pot with the stock and basil and blend until smooth.",8,["Pot","Blender"],["Stock","Basil"]),
  ("Season","Warm through and season to taste.",5,["Pot","Ladle"],[])],
 (5,22,11),True,72,
 [(4,2,"Roasting makes all the difference.",[1,6],[]),(7,5,"Swirled in some chilli oil.",[2],[])])
r("Red Lentil Soup",2,2,35,0,4,290,"2026-12-04",["#E07A2E","#8C3B1E","#F6D7A7"],
 [("Red lentils","250 g"),("Onion","1"),("Carrot","2"),("Ginger","a thumb"),("Coconut milk","200 ml"),("Stock","1 l"),("Lime","1")],
 [("Base","Cook the chopped onion, carrot and ginger in a little oil until soft.",8,["Pot"],["Onion","Carrot","Ginger"]),
  ("Simmer","Add the rinsed lentils and stock and simmer until the lentils fall apart, about 20 minutes.",20,["Pot","Spoon"],["Red lentils","Stock"]),
  ("Finish","Stir in the coconut milk, blend half, and finish with lime juice.",7,["Blender","Ladle"],["Coconut milk","Lime"])],
 (16,40,9),False,64,
 [(6,4,"Cheap, quick and so warming.",[1,3,4],[])])
r("Chicken & Barley Broth",2,6,90,1,6,340,"2026-09-14",["#C9A86A","#5F7F3B","#F3E7CF"],
 [("Chicken thighs","6"),("Pearl barley","150 g"),("Celery","2 sticks"),("Carrot","2"),("Thyme","4 sprigs"),("Bay leaf","2")],
 [("Poach","Cover the chicken with 2 l of water, add bay and thyme, and simmer for 40 minutes.",40,["Stock pot"],["Chicken thighs","Thyme","Bay leaf"]),
  ("Barley","Lift out the chicken. Add the barley and vegetables to the broth and simmer 35 minutes.",35,["Stock pot","Knife"],["Pearl barley","Celery","Carrot"]),
  ("Shred","Shred the chicken, return it to the pot and season.",15,["Forks","Ladle"],[])],
 (31,30,12),False,35)
r("Charred Corn Salad",3,4,20,0,2,260,"2026-12-12",["#F2C94C","#5C9E5A","#E4572E"],
 [("Corn cobs","2"),("Cherry tomatoes","200 g"),("Red onion","half"),("Coriander","a bunch"),("Lime","1"),("Chilli flakes","a pinch")],
 [("Char","Char the corn in a dry pan or on a grill until blackened in spots, then slice off the kernels.",10,["Grill pan","Knife"],["Corn cobs"]),
  ("Toss","Toss with the halved tomatoes, sliced onion and coriander.",6,["Bowl"],["Cherry tomatoes","Red onion","Coriander"]),
  ("Dress","Dress with lime, chilli and salt.",4,["Spoon"],["Lime","Chilli flakes"])],
 (7,38,9),True,58)
r("Fennel, Orange & Olive Salad",3,5,15,0,2,180,"2026-08-20",["#F29E4C","#C5D86D","#2E2A24"],
 [("Fennel","1 bulb"),("Oranges","2"),("Black olives","60 g"),("Olive oil","2 tbsp"),("Mint","a few leaves")],
 [("Shave","Slice the fennel as thin as you can.",5,["Mandoline","Bowl"],["Fennel"]),
  ("Segment","Peel and slice the oranges into rounds, catching the juice.",6,["Knife","Board"],["Oranges"]),
  ("Plate","Layer everything, spoon over the juice and oil, scatter olives and mint.",4,["Platter"],["Black olives","Olive oil","Mint"])],
 (3,20,10),False,22)
r("Warm Farro & Squash Salad",3,1,45,1,4,410,"2026-11-25",["#E08E2B","#6B8F3E","#8B5E3C"],
 [("Farro","200 g"),("Butternut squash","1 small"),("Kale","100 g"),("Goat cheese","100 g"),("Pumpkin seeds","30 g"),("Maple syrup","1 tbsp")],
 [("Roast squash","Cube the squash, toss with oil and maple, and roast at 210 °C for 30 minutes.",30,["Roasting tray","Oven"],["Butternut squash","Maple syrup"]),
  ("Cook farro","Boil the farro in salted water until tender, about 25 minutes, and drain.",25,["Pot","Sieve"],["Farro"]),
  ("Combine","Massage the kale with a little oil, then toss with farro, squash, goat cheese and seeds.",6,["Bowl"],["Kale","Goat cheese","Pumpkin seeds"])],
 (14,55,15),False,30)
r("Braised Short Ribs",4,5,200,2,4,720,"2026-10-28",["#5B2A1E","#A4462E","#D9B48F"],
 [("Short ribs","1.5 kg"),("Red wine","500 ml"),("Onion","2"),("Carrot","2"),("Tomato paste","2 tbsp"),("Stock","500 ml"),("Rosemary","2 sprigs")],
 [("Sear","Season the ribs and brown them hard on every side in a heavy pot. Set aside.",15,["Dutch oven","Tongs"],["Short ribs"]),
  ("Build","Soften the vegetables, stir in the tomato paste, then deglaze with the wine and reduce by half.",20,["Dutch oven","Wooden spoon"],["Onion","Carrot","Tomato paste","Red wine"]),
  ("Braise","Return the ribs, add stock and rosemary, cover and braise at 160 °C for 2½ hours.",150,["Oven","Lid"],["Stock","Rosemary"]),
  ("Reduce","Lift out the ribs and boil the sauce until glossy.",15,["Pot"],[])],
 (48,14,52),True,91,
 [(2,6,"Worth every minute. Made it for my mum's birthday.",[1,3,4,6],[]),(7,12,"Sauce was a bit thin, reduce longer than you think.",[5],[2])])
r("Jollof Rice",4,2,60,1,6,480,"2026-12-08",["#D1442E","#F08A24","#FCE3B5"],
 [("Long-grain rice","500 g"),("Tomatoes","4"),("Red peppers","2"),("Scotch bonnet","1"),("Onion","2"),("Tomato paste","3 tbsp"),("Stock","700 ml")],
 [("Blend","Blend the tomatoes, peppers, chilli and one onion into a smooth base.",5,["Blender"],["Tomatoes","Red peppers","Scotch bonnet","Onion"]),
  ("Fry the base","Fry the other onion, add tomato paste for 3 minutes, then the blended base; cook down by a third.",25,["Heavy pot","Wooden spoon"],["Tomato paste"]),
  ("Steam","Stir in the washed rice and stock, cover tightly and steam on low for 30 minutes without stirring.",30,["Heavy pot","Foil","Lid"],["Long-grain rice","Stock"])],
 (9,82,9),True,97,
 [(1,1,"The smoky bottom is the best bit.",[3,4,5,6,7],[]),(3,8,"Mine needed more stock, but delicious.",[2],[])])
r("Sheet-pan Harissa Chicken",4,1,45,0,4,520,"2026-12-14",["#B5402F","#F2B134","#4F7942"],
 [("Chicken thighs","8"),("Harissa","3 tbsp"),("New potatoes","600 g"),("Red onion","2"),("Lemon","1"),("Yoghurt","to serve")],
 [("Marinate","Rub the chicken with harissa, oil and salt.",5,["Bowl"],["Chicken thighs","Harissa"]),
  ("Roast","Spread on a tray with halved potatoes and onion wedges and roast at 220 °C for 35 minutes.",35,["Sheet pan","Oven"],["New potatoes","Red onion"]),
  ("Serve","Squeeze over the lemon and serve with yoghurt.",5,["Knife"],["Lemon","Yoghurt"])],
 (38,34,26),False,77)
r("Miso-glazed Salmon",4,7,25,1,2,430,"2026-11-03",["#F08A5D","#2F4858","#E8D5B7"],
 [("Salmon fillets","2"),("White miso","2 tbsp"),("Mirin","1 tbsp"),("Honey","1 tsp"),("Spring onion","2"),("Sesame seeds","1 tsp")],
 [("Glaze","Mix the miso, mirin and honey into a paste and spread over the salmon.",4,["Bowl","Brush"],["White miso","Mirin","Honey","Salmon fillets"]),
  ("Grill","Grill skin-side down for 10 minutes until the glaze caramelises.",10,["Grill","Tray"],[]),
  ("Finish","Scatter with spring onion and sesame.",2,["Knife"],["Spring onion","Sesame seeds"])],
 (34,10,22),True,70)
r("Mushroom Ragù Pappardelle",5,5,40,1,4,560,"2026-12-01",["#6B4F3A","#C9A66B","#E8DDC8"],
 [("Pappardelle","400 g"),("Mixed mushrooms","500 g"),("Shallots","3"),("Garlic","2 cloves"),("White wine","100 ml"),("Parmesan","50 g"),("Thyme","4 sprigs")],
 [("Brown","Chop the mushrooms small and fry in batches until deep brown.",12,["Wide pan"],["Mixed mushrooms"]),
  ("Sauce","Add shallots, garlic and thyme, then the wine; simmer 10 minutes with a ladle of water.",12,["Wide pan","Wooden spoon"],["Shallots","Garlic","White wine","Thyme"]),
  ("Toss","Cook the pasta, toss it through the ragù with pasta water and parmesan.",12,["Pot","Tongs"],["Pappardelle","Parmesan"])],
 (21,78,17),False,80,
 [(4,3,"Meatier than meat. Unreal.",[1,2],[])])
r("Lemon Orzo with Peas",5,4,20,0,2,430,"2026-11-18",["#F4D35E","#7FB069","#FAF3DD"],
 [("Orzo","200 g"),("Frozen peas","150 g"),("Lemon","1"),("Butter","25 g"),("Parmesan","40 g"),("Mint","a few leaves")],
 [("Toast","Toast the orzo in the butter for 2 minutes.",3,["Saucepan"],["Orzo","Butter"]),
  ("Cook","Add 500 ml hot water and simmer, stirring, for 10 minutes; add peas for the last 3.",10,["Saucepan","Spoon"],["Frozen peas"]),
  ("Finish","Stir in lemon zest and juice, parmesan and mint.",3,["Grater"],["Lemon","Parmesan","Mint"])],
 (17,66,12),False,44)
r("Kimchi Fried Rice",5,7,15,0,2,490,"2026-12-11",["#D7263D","#F4A259","#3B3B3B"],
 [("Cooked rice","400 g"),("Kimchi","150 g"),("Gochujang","1 tbsp"),("Eggs","2"),("Spring onion","2"),("Sesame oil","1 tsp")],
 [("Fry kimchi","Fry the chopped kimchi with gochujang for 3 minutes.",3,["Wok"],["Kimchi","Gochujang"]),
  ("Add rice","Add the cold rice and press it into the wok until crisp in places.",6,["Wok","Spatula"],["Cooked rice"]),
  ("Top","Fry the eggs, put them on top, finish with spring onion and sesame oil.",5,["Frying pan"],["Eggs","Spring onion","Sesame oil"])],
 (15,70,16),True,86)
r("Cold Sesame Noodles",5,7,15,0,2,520,"2026-07-30",["#C68B59","#2D6A4F","#F1E3CB"],
 [("Wheat noodles","250 g"),("Tahini","3 tbsp"),("Soy sauce","2 tbsp"),("Black vinegar","1 tbsp"),("Chilli oil","1 tbsp"),("Cucumber","1")],
 [("Cook","Cook the noodles, rinse under cold water and drain well.",6,["Pot","Colander"],["Wheat noodles"]),
  ("Sauce","Whisk tahini, soy, vinegar and chilli oil with a splash of water.",4,["Bowl","Whisk"],["Tahini","Soy sauce","Black vinegar","Chilli oil"]),
  ("Toss","Toss the noodles in the sauce and top with cucumber matchsticks.",4,["Tongs"],["Cucumber"])],
 (16,72,20),False,52)
r("Seeded Rye Loaf",6,3,240,2,8,190,"2026-10-15",["#6E4B2A","#B08856","#EDE0C8"],
 [("Rye flour","300 g"),("Strong white flour","200 g"),("Mixed seeds","100 g"),("Yeast","7 g"),("Treacle","1 tbsp"),("Salt","10 g")],
 [("Mix","Mix everything with 400 ml warm water into a sticky dough. Do not knead.",10,["Bowl","Spatula"],["Rye flour","Strong white flour","Mixed seeds","Yeast","Treacle","Salt"]),
  ("Prove","Scrape into a lined tin, cover and prove until risen by half, about 2 hours.",120,["Loaf tin"],[]),
  ("Bake","Bake at 220 °C for 50 minutes. Cool completely before slicing.",50,["Oven","Rack"],[])],
 (6,33,4),False,38)
r("Cardamom Buns",6,3,150,2,12,280,"2026-12-06",["#C99A5B","#5B3A1A","#FFF3DD"],
 [("Flour","500 g"),("Milk","250 ml"),("Butter","150 g"),("Sugar","90 g"),("Cardamom","2 tsp"),("Yeast","7 g"),("Egg","1")],
 [("Dough","Warm the milk with 50 g butter, then mix with flour, 40 g sugar, yeast and the egg. Knead 10 minutes.",15,["Stand mixer"],["Flour","Milk","Yeast","Egg"]),
  ("Prove","Cover and leave to double, about an hour.",60,["Bowl"],[]),
  ("Fill and shape","Roll out, spread with the rest of the butter beaten with sugar and cardamom, fold, cut strips and twist into knots.",25,["Rolling pin","Knife"],["Butter","Sugar","Cardamom"]),
  ("Bake","Prove 30 minutes more, then bake at 200 °C for 12 minutes.",42,["Oven","Tray"],[])],
 (6,38,12),True,93,
 [(5,2,"These disappeared in an hour.",[1,2,3,8],[]),(6,15,"Knotting is fiddly at first, watch a video.",[],[7])])
r("Olive Oil Focaccia",6,5,180,1,8,240,"2026-09-03",["#E1B04A","#4A6B3A","#F6E7C1"],
 [("Strong white flour","500 g"),("Yeast","7 g"),("Olive oil","80 ml"),("Flaky salt","1 tsp"),("Rosemary","2 sprigs")],
 [("Mix","Mix the flour, yeast, 400 ml water and salt into a wet dough. Rest 30 minutes.",35,["Bowl"],["Strong white flour","Yeast"]),
  ("Fold","Stretch and fold four times over two hours.",120,["Bowl"],[]),
  ("Bake","Oil a tin, dimple the dough, add rosemary and salt and bake at 230 °C for 25 minutes.",25,["Baking tin","Oven"],["Olive oil","Flaky salt","Rosemary"])],
 (7,36,9),False,62)
r("Brown Butter Pear Cake",7,8,70,1,8,360,"2026-11-21",["#C2A878","#8E6C3A","#F7EDD9"],
 [("Pears","3"),("Butter","150 g"),("Flour","180 g"),("Ground almonds","60 g"),("Sugar","120 g"),("Eggs","3")],
 [("Brown the butter","Cook the butter until it smells nutty and the solids turn golden. Cool slightly.",8,["Saucepan"],["Butter"]),
  ("Batter","Whisk the eggs and sugar until pale, fold in flour, almonds and the butter.",10,["Bowl","Whisk"],["Eggs","Sugar","Flour","Ground almonds"]),
  ("Bake","Pour into a tin, press in sliced pears and bake at 180 °C for 45 minutes.",45,["Cake tin","Oven"],["Pears"])],
 (6,40,20),True,68)
r("Dark Chocolate Mousse",7,8,20,1,4,330,"2026-12-13",["#3E2723","#8D6E63","#F3E5D8"],
 [("Dark chocolate","150 g"),("Eggs","3"),("Sugar","1 tbsp"),("Salt","a pinch"),("Raspberries","to serve")],
 [("Melt","Melt the chocolate gently and let it cool a little.",6,["Bowl","Saucepan"],["Dark chocolate"]),
  ("Whip","Whisk the whites with salt and sugar to soft peaks. Beat the yolks into the chocolate.",8,["Whisk","Bowl"],["Eggs","Sugar","Salt"]),
  ("Fold","Fold the whites in, in three goes, and chill at least 2 hours.",6,["Spatula","Glasses"],["Raspberries"])],
 (8,24,22),False,75)
r("Roasted Plums with Yoghurt",7,8,30,0,4,190,"2026-10-09",["#6A2C70","#E06C75","#FFF5F5"],
 [("Plums","8"),("Honey","2 tbsp"),("Orange","1"),("Cinnamon","1 stick"),("Greek yoghurt","300 g")],
 [("Prepare","Halve and stone the plums and lay them cut-side up in a dish.",5,["Baking dish","Knife"],["Plums"]),
  ("Roast","Drizzle with honey and orange juice, add the cinnamon and roast at 190 °C for 20 minutes.",20,["Oven"],["Honey","Orange","Cinnamon"]),
  ("Serve","Serve warm over cold yoghurt with the juices.",3,["Spoon"],["Greek yoghurt"])],
 (9,28,4),False,33)
r("Hibiscus Iced Tea",8,2,15,0,4,60,"2026-08-04",["#A4133C","#FF8FA3","#FFF0F3"],
 [("Dried hibiscus","20 g"),("Ginger","a thumb"),("Mint","a few sprigs"),("Honey","2 tbsp"),("Lime","1")],
 [("Steep","Pour 1 l boiling water over the hibiscus and sliced ginger. Steep 10 minutes.",10,["Jug","Kettle"],["Dried hibiscus","Ginger"]),
  ("Sweeten","Strain, stir in honey and lime, and chill.",3,["Sieve"],["Honey","Lime"]),
  ("Serve","Serve over ice with mint.",2,["Glasses"],["Mint"])],
 (0,15,0),False,26)
r("Golden Milk",8,4,10,0,1,180,"2026-12-15",["#E9B824","#B5651D","#FFF8E1"],
 [("Milk","250 ml"),("Turmeric","1 tsp"),("Ginger","½ tsp"),("Cinnamon","a pinch"),("Black pepper","a pinch"),("Honey","1 tsp")],
 [("Warm","Whisk the spices into the milk and warm until steaming.",5,["Saucepan","Whisk"],["Milk","Turmeric","Ginger","Cinnamon","Black pepper"]),
  ("Sweeten","Take off the heat and stir in the honey.",2,["Mug"],["Honey"])],
 (8,20,8),False,48)

data = dict(categories=[dict(id=i,name=n,color=c) for i,n,c in cats],
 users=[dict(id=i,name=n,bio=b,email=e,phone=p,followers=f,following=g,
   place=(dict(x=places[i][0],y=places[i][1],km=places[i][2]) if i in places else None)) for i,n,b,e,p,f,g in users],
 recipes=R,
 notifications=[
  dict(id=1,title="Your buns are a hit",text="Theo's Cardamom Buns got 40 new favourites today.",hours_ago=2,read=False),
  dict(id=2,title="New from Mara",text="Mara Okafor posted Jollof Rice.",hours_ago=5,read=False),
  dict(id=3,title="Review reply",text="Jules replied to your review of Green Shakshuka.",hours_ago=26,read=True),
  dict(id=4,title="Weekly picks",text="Seven soups to see you through a cold week.",hours_ago=30,read=False),
  dict(id=5,title="Cookbook shared",text="Priya added your Weeknights cookbook to her library.",hours_ago=80,read=True),
  dict(id=6,title="Welcome to Ladle",text="Save a recipe to start your first cookbook.",hours_ago=200,read=True)],
 cookbooks=[dict(id=1,name="Weeknights",recipes=[12,16,15]),dict(id=2,name="Baking day",recipes=[19,20])],
 favourites=[12,16,15,19,20,1],
)
json.dump(data, open(sys.argv[1],"w"), indent=1, ensure_ascii=False)
print(len(R),"recipes")
