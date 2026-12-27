# Forge Studio UI

Open `index.html` in a browser, or press the **Open Forge Studio**
button in the header. No server needed: Three.js is bundled into the
page, so it also runs from a double-clicked file. `manifest.json` and
`icon.svg` make it installable as an app when hosted; a full installer
comes when the app is done, and then one app icon opens the studio.

Regenerate `index.html` after changing materials, objects or the
template:

```bash
python3 ui/build.py
```

## Flow

1. Select materials with typing autocomplete, or the Browse button at
   the top right, which opens a modal dialog box with all 241
   materials grouped by category. Lock materials.
2. Select objects the same way, all 506 grouped by category. Choose a
   color when the object can have multiple colors. Lock objects.
3. Choose the ground: grass, marble, carpet, concrete, wood, sand,
   rock or tile, with an exact color picker. The 3D ground shows
   exactly the chosen color. Lock ground.
4. Forge. Objects are inserted **standing on the ground itself**, never
   dropped in from above.

## 3D world principles

Objects are three-dimensional with realistic materials: glass
transmits light, metal reflects, wood is matte, honey is a glossy
viscous blob. Lighting, soft shadows and ground texture follow the
chosen ground type and exact color.

- Gravity is 9.81 m/s². Drag with the mouse, scroll while dragging to
  lift, right-drag to orbit. Click an object and type an action at its
  top right: topple, rotate, push, pull, put on ground, drop on
  ground, lift, spin, shake.
- Stacking: an object kept over another stays there when the lower
  object can bear the load. Every object has a load capacity derived
  from its failure mode and mass, shown in the Inspector with the
  current load. When the load exceeds capacity, the lower object is
  crushed, torn, cracked or shattered the way its material fails, and
  the upper object falls.
- Glass dropped from height onto a hard ground or object shatters
  into 3D fragments. It never reforms. There is no reset action.
- Paper crushes, butter and fruit squash, honey spreads, balls bounce
  and recover. Ground hardness, friction and restitution decide how
  much damage a landing does: carpet cushions, marble and rock break.

## Save and load .wmo

**Save .wmo** downloads the selected object, or every forged object,
as `.wmo` files with color, state, position, load capacity and ground
recorded in `scene_state`. **Load .wmo** reads `.wmo` files back and
places them standing on the ground.
