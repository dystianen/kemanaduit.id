/** Longest side sent to the server: plenty for reading a receipt, small to upload. */
const MAX_SIDE = 1600
const QUALITY = 0.82

/**
 * Shrinks a photo to a JPEG (max 1600 px) and returns its base64 (no `data:` prefix).
 * Phone photos are often 3–8 MB; this keeps uploads around 200–400 KB.
 * Falls back to the original file when the browser cannot decode it (e.g. HEIC).
 */
export async function prepareReceiptImage(file: File): Promise<{ image: string; mime: string }> {
  try {
    const bitmap = await createImageBitmap(file)
    const scale = Math.min(1, MAX_SIDE / Math.max(bitmap.width, bitmap.height))
    const canvas = document.createElement('canvas')
    canvas.width = Math.round(bitmap.width * scale)
    canvas.height = Math.round(bitmap.height * scale)
    canvas.getContext('2d')?.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
    bitmap.close()
    const blob = await new Promise<Blob | null>((r) => canvas.toBlob(r, 'image/jpeg', QUALITY))
    if (blob) return { image: await toBase64(blob), mime: 'image/jpeg' }
  } catch {
    // Not decodable here: send as is.
  }
  return { image: await toBase64(file), mime: file.type || 'image/jpeg' }
}

export async function toBase64(blob: Blob): Promise<string> {
  const url = await new Promise<string>((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => resolve(String(reader.result))
    reader.onerror = () => reject(reader.error ?? new Error('read failed'))
    reader.readAsDataURL(blob)
  })
  return url.slice(url.indexOf(',') + 1)
}
