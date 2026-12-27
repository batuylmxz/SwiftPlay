from PIL import Image, ImageDraw, ImageFilter

img = Image.new("RGBA", (1024, 1024))
ImageDraw.Draw(img).rounded_rectangle((32, 32, 992, 992), 230, fill=(0, 0, 0, 255), outline=(255, 255, 255, 30), width=6)
tri = [(370, 270), (780, 512), (370, 754)]
glow = Image.new("RGBA", img.size)
ImageDraw.Draw(glow).polygon(tri, fill=(255, 102, 0, 210))
img.alpha_composite(glow.filter(ImageFilter.GaussianBlur(55)))
draw = ImageDraw.Draw(img)
draw.polygon(tri, fill=(255, 102, 0, 255))
glass = Image.new("RGBA", img.size)
ImageDraw.Draw(glass).polygon([(400, 325), (720, 512), (400, 512)], fill=(255, 255, 255, 60))
img.alpha_composite(glass)
img.save("icon.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
