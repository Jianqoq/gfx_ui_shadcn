export async function readBadgePixels(page, clip) {
  const screenshot = await page.screenshot({ clip });
  return page.evaluate(async source => {
    const image = new Image();
    image.src = source;
    await image.decode();
    const canvas = document.createElement("canvas");
    canvas.width = image.width;
    canvas.height = image.height;
    const ctx = canvas.getContext("2d");
    ctx.drawImage(image, 0, 0);
    const pixels = ctx.getImageData(0, 0, image.width, image.height).data;
    return Array.from({ length: image.height }, (_, row) =>
      Array.from({ length: image.width }, (_, col) => {
        const i = (row * image.width + col) * 4;
        return (pixels[i] << 16) | (pixels[i + 1] << 8) | pixels[i + 2];
      }));
  }, `data:image/png;base64,${screenshot.toString("base64")}`);
}
