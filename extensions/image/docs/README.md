# image

<p align="center">
  <img src="../videos/photo-lab.webp" alt="The photo lab: filters, the SVD at three ranks, sepia" width="640">
</p>

Pictures as X_eTaL arrays: a PNG, JPEG or OpenEXR read into a Float
array -- height by width for gray, height by width by 3 for color,
height by width by 4 for color with alpha -- and an array written back
as a picture, through the `image` crate. PNG and JPEG hold values from
0 to 1, at 8 bits a channel or (PNG) 16; OpenEXR holds 32-bit floats as
they are, for scene-linear pictures. Once a photo is an array, X_eTaL does the rest:
filters, edges, statistics, compression.

- Package: `extensions/image/` (`extension.toml`; library
  `xetal_ext_image`: `libxetal_ext_image.dylib` on macOS, `.so` on
  Linux)
- Facade: `lib/Image.xtl`, recommended alias `im:`
- Native crates: `image` 0.25 (PNG, JPEG and OpenEXR only); `tempfile`
  for tests

## From X_eTaL

```
"im:" u_se< "Image"
p := im:g_ray "demos/data/photo.jpg"        # h by w, 0 (black) to 1 (white)
im:s_ize "demos/data/photo.jpg"              # height width
e := 0.0 m_ax p - 1 o_-_2 p                  # a vertical-edge filter, in X_eTaL
"work/edges.png" im:w_rite! 4.0 * e          # back to a PNG
```

| Export | Type | What |
| ------ | ---- | ---- |
| `im:r_ead path` | `Char -> Float` | the picture as it is: h by w (gray) or h by w by 3 (color); alpha dropped |
| `im:r_eadAlpha path` | `Char -> Float` | the picture with its alpha: h by w by 4 (red, green, blue, alpha, not premultiplied); alpha 1 where the file has none |
| `im:d_epth path` | `Char -> Int` | bits a channel (8, 16, or 32 for floats) and the file's channels (1 gray, 2 gray and alpha, 3 color, 4 color and alpha) |
| `im:g_ray path` | `Char -> Float` | the picture in gray (its luminance), h by w |
| `im:s_ize path` | `Char -> Int` | height and width, without reading the pixels |
| `path im:w_rite! a` | `Num a => Char -> a -> Int` | the array (h by w, h by w by 3 or h by w by 4) as a PNG or a JPEG, by the name's extension, at 8 bits a channel, values clamped to 0..1 (NaN is 0); as an OpenEXR (`.exr`), 32-bit floats as they are; how many pixels |
| `path im:w_rite16! a` | `Num a => Char -> a -> Int` | the array as a PNG at 16 bits a channel, values clamped to 0..1; how many pixels |
| `(h c_at w) im:r_esize a` | `(Num a, Num b) => a -> b -> Float` | the picture resampled to h by w (Lanczos), at 8 bits a channel; gray stays gray, alpha stays |

Native functions: `read`, `read_alpha`, `gray`, `size`, `depth`,
`write`, `write16`, `resize` (`just list`).

Each level reads at the file's own depth: an 8-bit level k as k / 255,
a 16-bit one as k / 65535, a float as it is. So a picture written and
read back is the same array: exactly at 8 bits for values that are
steps of 1/255, at 16 bits for steps of 1/65535, and as OpenEXR for
every value a 32-bit float holds (others are rounded to one; nothing
is clamped, so values above 1 and below 0 stay).

Alpha is not premultiplied: the color is the color, the alpha how much
of it covers the pixel. A JPEG has no alpha, so writing h by w by 4 as
one is refused. OpenEXR here is color: a gray array is written with
its value in each channel and reads back h by w by 3; `im:g_ray` is
for PNG and JPEG. Files are named by paths under the working
directory (or `XETAL_IMAGE_ROOT`): relative, with no `..`. Pictures are
limited to 64 megapixels. Arrays cross the `ext:` bridge as text
(about 0.35 microseconds a number), so a 400 by 300 color photo takes
a few tenths of a second each way: read once, compute, write once.

## Build and test

```sh
just build      # the native library and xetal-x
just test       # Rust tests (rust/tests) and reg-rs tests (tests/)
just list       # the functions as xetal-x sees them
```

The tests make their pictures (nothing is downloaded): gray and color
written and read back exactly, values clamped, JPEG by the name,
resizing, alpha kept, 16 bits a channel, floats through OpenEXR, the
errors. The reg-rs tests pin the facade's types, round trips from
X_eTaL (8 bits; alpha, 16 bits and floats), and the errors for a path
outside and for a JPEG with alpha.

## Demos

- `demos/photo-lab.xtl` (`just demo image photo-lab`; pictures in
  `work/photo-lab/`): a photo is an array. Buzz Aldrin on the Moon
  (Apollo 11, NASA, public domain; `demos/data/PROVENANCE.txt`), read
  in gray and resized to 240 by 246, then, all in X_eTaL:
  - a box blur, a sharpen and Sobel edges, each by rotating the array
    and summing (the idiom of Life: every pixel and its eight
    neighbors at once; the borders wrap, so the edge picture has a
    frame);
  - a sepia toning: every pixel's red, green and blue times one 3 by
    3 matrix, an inner product over the last axis;
  - the SVD (the linalg extension): the photo as a sum of rank-1
    pictures, rebuilt from the largest 5, 20 and 50 -- 94%, 98% and
    99% of the energy, storing 4%, 17% and 41% of the numbers, off by
    0.107, 0.066 and 0.039 (root mean square, on 0 to 1).

  It runs in under 3 seconds (release build); `image-demo-photo-lab`
  pins its numbers.

## Recording

`videos/photo-lab.webm` (and `.webp`) show the photo lab's three
pictures in turn (`just videos image`): the demo runs, then its PNGs
become the frames (`videos/photo-lab.pics`).
