// Prepara a imagem do logo: reduz para no máx. 256 px e regrava como PNG (remove metadados/EXIF).

export const LOGO_TYPES = ["image/png", "image/jpeg", "image/webp"];
export const LOGO_MAX_INPUT = 5 * 1024 * 1024;
const MAX_SIDE = 256;

/** Dimensões finais mantendo a proporção, sem ampliar. */
export function fitWithin(w: number, h: number, max = MAX_SIDE): { w: number; h: number } {
  if (w <= 0 || h <= 0) return { w: 0, h: 0 };
  const k = Math.min(1, max / Math.max(w, h));
  return { w: Math.max(1, Math.round(w * k)), h: Math.max(1, Math.round(h * k)) };
}

export async function logoFromFile(file: File): Promise<string> {
  if (!LOGO_TYPES.includes(file.type)) throw new Error("Use uma imagem PNG, JPEG ou WebP.");
  if (file.size > LOGO_MAX_INPUT) throw new Error("Imagem muito grande (máx. 5 MB).");
  const url = URL.createObjectURL(file);
  try {
    const img = new Image();
    img.src = url;
    await img.decode().catch(() => {
      throw new Error("Não foi possível ler a imagem.");
    });
    const { w, h } = fitWithin(img.naturalWidth, img.naturalHeight);
    if (!w) throw new Error("Não foi possível ler a imagem.");
    const canvas = document.createElement("canvas");
    canvas.width = w;
    canvas.height = h;
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("Não foi possível processar a imagem.");
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(img, 0, 0, w, h);
    return canvas.toDataURL("image/png");
  } finally {
    URL.revokeObjectURL(url);
  }
}
