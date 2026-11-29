#!/usr/bin/env python3
import math
from PIL import Image, ImageEnhance, ImageFilter

def make_minecraft_icon():
    # 1. Load textures
    top_tex = Image.open('assets/minecraft/textures/block/grass_block_top.png').convert('RGBA')
    side_tex = Image.open('assets/minecraft/textures/block/grass_block_side.png').convert('RGBA')
    title_tex = Image.open('assets/minecraft/textures/gui/title/minecraft.png').convert('RGBA')

    # Tint top grass texture with Minecraft biome green (79, 192, 90)
    # The greyscale top texture needs color multiplication
    top_colored = Image.new('RGBA', top_tex.size)
    r_tint, g_tint, b_tint = 0x79 / 255.0, 0xC0 / 255.0, 0x5A / 255.0
    for y in range(top_tex.height):
        for x in range(top_tex.width):
            r, g, b, a = top_tex.getpixel((x, y))
            top_colored.putpixel((x, y), (int(r * r_tint), int(g * g_tint), int(b * b_tint), a))

    # Scale textures up to high res (e.g. 256x256 using nearest neighbor for crisp pixel art)
    N = 256
    top_hires = top_colored.resize((N, N), Image.NEAREST)
    side_hires = side_tex.resize((N, N), Image.NEAREST)

    # Shading for left (0.8) and right (0.6) faces
    left_tex = side_hires.copy()
    left_enhancer = ImageEnhance.Brightness(left_tex)
    left_shaded = left_enhancer.enhance(0.82)

    right_tex = side_hires.copy()
    right_enhancer = ImageEnhance.Brightness(right_tex)
    right_shaded = right_enhancer.enhance(0.62)

    # Exact 3D Isometric Projection
    # Screen size 512x512
    img = Image.new('RGBA', (512, 512), (0, 0, 0, 0))

    # We map isometric projection:
    # 3D axes:
    # Origin is center of the cube (256, 230)
    # Isometric angles: 30 degrees (dx = cos(30)*L, dy = sin(30)*L)
    # In 2:1 dimetric pixel art (standard Minecraft projection):
    # vector along X (right face): dx = 2, dy = 1
    # vector along Z (left face):  dx = -2, dy = 1
    # vector along Y (vertical):   dx = 0, dy = -2
    
    # Let cube radius = 140
    # Center vertex (front top corner of cube):
    cx = 256
    cy = 220
    
    # 2:1 dimetric slope
    # Top face:
    # Center (front-top): (cx, cy)
    # Left corner: (cx - 160, cy - 80)
    # Right corner: (cx + 160, cy - 80)
    # Back corner: (cx, cy - 160)
    
    # Left face:
    # Top-right: (cx, cy)
    # Top-left: (cx - 160, cy - 80)
    # Bottom-left: (cx - 160, cy + 100)
    # Bottom-right: (cx, cy + 180)
    
    # Right face:
    # Top-left: (cx, cy)
    # Top-right: (cx + 160, cy - 80)
    # Bottom-right: (cx + 160, cy + 100)
    # Bottom-left: (cx, cy + 180)

    # Let's render by drawing each pixel (u, v) in [0..N-1]
    # For top face:
    # point(u, v) where u goes along left axis (u: 0..1), v goes along right axis (v: 0..1)
    # px = cx - u*160 + v*160
    # py = cy - u*80 - v*80
    
    # To avoid subpixel holes, we can use polygon/quad transforms:
    # Pillow's transform with Image.QUAD:
    # QUAD takes (x0, y0, x1, y1, x2, y2, x3, y3) in source coordinates,
    # mapping to destination bounding box.
    # But even better: PIL.ImageTransform.MeshTransform or just drawing quadrilaterals by forward rasterization.
    
    # Let's do forward splatting with supersampling or raycasting:
    # Raycasting onto the 3 planes is 100% hole-free and subpixel perfect!
    # For each pixel (X, Y) in 512x512:
    
    # Matrix for Top Face:
    # X - cx = -160 * u + 160 * v  =>  v - u = (X - cx)/160
    # Y - cy = -80 * u - 80 * v    =>  u + v = -(Y - cy)/80
    # Adding them: 2v = -(Y - cy)/80 + (X - cx)/160
    # Subtracting: 2u = -(Y - cy)/80 - (X - cx)/160
    
    # Left Face:
    # X - cx = -160 * u
    # Y - cy = -80 * u + 180 * v
    # => u = -(X - cx)/160
    # => v = ((Y - cy) + 80 * u) / 180
    
    # Right Face:
    # X - cx = 160 * u
    # Y - cy = -80 * u + 180 * v
    # => u = (X - cx)/160
    # => v = ((Y - cy) + 80 * u) / 180

    for py in range(512):
        for px in range(512):
            # Check Top Face
            u_plus_v = -(py - cy) / 80.0
            v_minus_u = (px - cx) / 160.0
            u_top = (u_plus_v - v_minus_u) / 2.0
            v_top = (u_plus_v + v_minus_u) / 2.0
            
            if 0.0 <= u_top <= 1.0 and 0.0 <= v_top <= 1.0:
                # Top face
                tx = int(u_top * (N - 1))
                ty = int(v_top * (N - 1))
                img.putpixel((px, py), top_hires.getpixel((tx, ty)))
                continue

            # Check Left Face (px <= cx)
            if px <= cx:
                u_left = -(px - cx) / 160.0
                if 0.0 <= u_left <= 1.0:
                    v_left = ((py - cy) + 80.0 * u_left) / 180.0
                    if 0.0 <= v_left <= 1.0:
                        tx = int(u_left * (N - 1))
                        ty = int(v_left * (N - 1))
                        img.putpixel((px, py), left_shaded.getpixel((tx, ty)))
                        continue

            # Check Right Face (px >= cx)
            if px >= cx:
                u_right = (px - cx) / 160.0
                if 0.0 <= u_right <= 1.0:
                    v_right = ((py - cy) + 80.0 * u_right) / 180.0
                    if 0.0 <= v_right <= 1.0:
                        tx = int(u_right * (N - 1))
                        ty = int(v_right * (N - 1))
                        img.putpixel((px, py), right_shaded.getpixel((tx, ty)))
                        continue

    # Now add title banner!
    # title_tex is roughly 1064 x 168 (or similar).
    # Let's scale it so it spans across the lower part of the icon: width = 480
    tw, th = title_tex.size
    aspect = th / tw
    target_w = 480
    target_h = int(target_w * aspect)
    title_scaled = title_tex.resize((target_w, target_h), Image.LANCZOS)
    
    # Shadow for title
    shadow = Image.new('RGBA', (target_w + 16, target_h + 16), (0, 0, 0, 0))
    # Draw blurred black version of title
    black_title = Image.new('RGBA', title_scaled.size, (0, 0, 0, 220))
    black_title.putalpha(title_scaled.split()[3])
    shadow.paste(black_title, (8, 8))
    shadow = shadow.filter(ImageFilter.GaussianBlur(radius=4))
    
    title_x = (512 - target_w) // 2
    title_y = 350
    
    img.alpha_composite(shadow, (title_x - 8, title_y - 4))
    img.alpha_composite(title_scaled, (title_x, title_y))

    img.save('assets/minecraft.png', 'PNG')
    img.save('/mnt/c/Users/postb/.gemini/antigravity/brain/e8ca1e90-975e-49e7-9894-49eebc3b1d52/minecraft_new.png', 'PNG')
    print("Successfully generated assets/minecraft.png!")

if __name__ == '__main__':
    make_minecraft_icon()
