## Bounce

Go slightly past the final value, then settle.

### Overshoot after keyframes
> Scale, Position, Rotation

Keep the last keyframe linear.

```js
amp = 0.05;   // bounce size (0.02-0.03 for big Position moves)
freq = 2.5;   // bounce speed
decay = 8;    // how fast it settles

n = 0;
if (numKeys > 0) {
  n = nearestKey(time).index;
  if (key(n).time > time) n--;
}
t = n > 0 ? time - key(n).time : 0;
if (n > 0 && t < 1) {
  v = velocityAtTime(key(n).time - thisComp.frameDuration / 10);
  value + v * amp * Math.sin(freq * t * 2 * Math.PI) / Math.exp(decay * t);
} else {
  value;
}
```

### Pop in, no keyframes
> Scale

Starts at the layer's in point and peaks around 112%.

```js
t = Math.max(0, time - inPoint);
s = 1 - Math.exp(-8 * t) * Math.cos(12 * t);
value * s;
```

## Float

Keep layers from sitting still.

### Gentle float
> Position, Orientation

```js
wiggle(0.5, 3)
```

### Camera shake
> Position

```js
wiggle(12, 15)
```

### Shake that fades out
> Position

Starts at the layer's in point.

```js
dur = 0.5;    // seconds
amount = 40;  // pixels
wiggle(15, linear(time, inPoint, inPoint + dur, amount, 0));
```

### Wiggle up and down only
> Position

Doesn't work if Position is separated.

```js
w = wiggle(1, 20);
value + [0, w[1] - value[1]];
```

### Smooth hover
> Position

Doesn't work if Position is separated.

```js
height = 10;  // pixels
speed = 0.5;  // cycles per second
value + [0, Math.sin(time * speed * 2 * Math.PI) * height];
```

### Choppy, low-FPS wiggle
> Position, Rotation

```js
posterizeTime(8);
wiggle(4, 10);
```

## Motion

Constant movement without keyframes.

### Spin
> Rotation

60 = degrees per second.

```js
value + time * 60
```

### Slow zoom drift
> Scale

Grows to 104% over the layer's length.

```js
value * linear(time, inPoint, outPoint, 1, 1.04)
```

## Loops

Repeat an animation. These need at least two keyframes.

### Repeat
> Any keyframes

Starts over from the first keyframe.

```js
loopOut("cycle")
```

### Ping-pong
> Any keyframes

Plays forward, then backward.

```js
loopOut("pingpong")
```

### Keep going
> Any keyframes

Carries on at the last speed.

```js
loopOut("continue")
```

### Repeat and add on
> Any keyframes

Each loop starts where the last one ended.

```js
loopOut("offset")
```

## Opacity

Fades and flickers.

### Fade in and out
> Opacity

Matches the layer's length.

```js
f = 0.3;  // fade length in seconds
fadeIn = linear(time, inPoint, inPoint + f, 0, 1);
fadeOut = linear(time, outPoint - f, outPoint, 1, 0);
value * Math.min(fadeIn, fadeOut);
```

### Flicker
> Opacity

```js
posterizeTime(12);
random(60, 100);
```

### Blink on and off
> Opacity

```js
Math.floor(time * 2) % 2 == 0 ? 100 : 0
```

## Text

Counters, typing and scrambles.

### Random number (ms counter)
> Source Text

```js
posterizeTime(8);
Math.round(random(11, 20)) + " ms";
```

### Count up
> Source Text

Starts at the layer's in point, with commas for thousands.

```js
from = 0;
to = 823;
dur = 1.5;  // seconds
n = Math.round(ease(time, inPoint, inPoint + dur, from, to));
String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ",") + " FPS";
```

### Typewriter
> Source Text

```js
speed = 20;  // letters per second
n = Math.max(0, Math.floor((time - inPoint) * speed));
text.sourceText.substr(0, n);
```

### Letter scramble
> Character Offset

Goes inside a text Animator.

```js
posterizeTime(12);
Math.floor(random(1, 25));
```

### Keep text centered on its anchor point
> Anchor Point

Paste it on the text layer.

```js
r = sourceRectAtTime(time, false);
[r.left + r.width / 2, r.top + r.height / 2];
```

## Links

Make one layer drive another.

### Box that resizes to fit text
> Rectangle Size

On a shape layer's Rectangle Path. Change `"My Text"` to your layer's name.

```js
r = thisComp.layer("My Text").sourceRectAtTime(time, false);
pad = [80, 40];
[r.width + pad[0], r.height + pad[1]];
```

### Follow another layer with a delay
> Position

Both layers should be unparented.

```js
delay = 0.1;  // seconds
thisComp.layer("Leader").transform.position.valueAtTime(time - delay);
```

### Stagger duplicated layers
> Any keyframes

Each layer copies the one above it, slightly later. Leave it off the top layer, and change `scale` to match your property.

```js
delay = 0.05;  // seconds
thisComp.layer(index - 1).transform.scale.valueAtTime(time - delay);
```

### Control a value with a slider
> Opacity, Rotation

Add Effect > Expression Controls > Slider Control to a null named `CTRL`. Works on any single-number property.

```js
thisComp.layer("CTRL").effect("Slider Control")("Slider")
```

## Polish

Small touches. Keep them subtle.

### Hit on the beat
> Glow Exposure

Select the layer and press `*` on the numpad to add a marker on each beat.

```js
amount = 0.4;
m = thisLayer.marker;
n = 0;
if (m.numKeys > 0) {
  n = m.nearestKey(time).index;
  if (m.key(n).time > time) n--;
}
t = n > 0 ? time - m.key(n).time : 99;
value + amount * Math.exp(-6 * t);
```

### Hit on the beat (Scale)
> Scale

Uses the same `*` markers.

```js
amount = 0.05;
m = thisLayer.marker;
n = 0;
if (m.numKeys > 0) {
  n = m.nearestKey(time).index;
  if (m.key(n).time > time) n--;
}
t = n > 0 ? time - m.key(n).time : 99;
value * (1 + amount * Math.exp(-6 * t));
```

### Lean into movement
> Rotation

Use Z Rotation if the layer is 3D. Reacts to the layer's own Position keyframes, not the camera's.

```js
v = transform.position.velocity[0];
value + clamp(v * 0.005, -10, 10);
```

### Breathing glow
> Glow Exposure

```js
value + Math.sin(time * 2) * 0.04
```

### Pulse with the music
> Scale

First right-click the audio > Keyframe Assistant > Convert Audio to Keyframes. If it barely moves, lower the `20`.

```js
a = thisComp.layer("Audio Amplitude").effect("Both Channels")("Slider");
value * linear(a, 0, 20, 1, 1.05);
```

### Camera autofocus
> Focus Distance

Goes on the camera, with Depth of Field on. Change `"Card"` to your layer's name.

```js
target = thisComp.layer("Card");
length(toWorld([0, 0, 0]), target.toWorld(target.anchorPoint));
```

## Help

Pasting expressions and fixing common problems.

### Using expressions

**How to use:** `Alt`-click (Mac: `Option`-click) a property's stopwatch, then paste.

**Copy to other layers:** select the property, then Edit > Copy Expression Only.

**Engine:** File > Project Settings > Expressions > JavaScript.

### Quick fixes

- **Nothing happens:** check that the expression is switched on (the `=` icon) and the layer name matches exactly.
- **"Dimension" error:** the property needs `[x, y]`, but the expression gives one number, or the reverse. Separated Position also causes this.
- **No bounce:** the last keyframe is eased. Make it linear.
- **Slow previews:** right-click the property > Keyframe Assistant > Convert Expression to Keyframes.
