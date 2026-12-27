# Forge Studio UI

Open `index.html` in a browser. No server needed. The 241 materials and
506 objects are embedded in the page, generated from
`../material-modeling/materials/` and `../real-life-objects/objects/`.
`index.template.html` is the source template; regenerate `index.html`
by injecting the material and object data in place of `__DATA__`.

Flow, CAD style on a white canvas:

1. Select materials with typing autocomplete, or use the Browse button
   at the top right of the panel to choose from all 241 materials,
   grouped by category. Lock materials.
2. Select objects with typing autocomplete, or use the Browse button
   at the top right of the panel to choose from all 506 objects,
   grouped by category. Objects using the locked
   materials come first. Choose a color when the object can have
   multiple colors. Lock objects.
3. Choose the ground: grass, marble, carpet, concrete, wood, sand,
   rock or tile, with an exact color picker. The canvas ground shows
   exactly the chosen color. Lock ground.
4. Forge. Objects appear on the white canvas and fall under gravity
   (9.81 m/s², scaled to pixels) onto the ground at the bottom.
   Ground friction, hardness and restitution affect bounce and damage.

Drag objects with the mouse and throw them. Click an object and type an
action at its top right, with autocomplete: topple, rotate, push, pull,
put on ground, drop on ground, lift, spin, shake, reset object.

Behaviour is realistic and mostly irreversible: glass dropped hard on a
hard ground shatters into fragments and never reassembles, paper
crushes, balls bounce, honey spreads.
