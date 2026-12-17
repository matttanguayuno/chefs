
let localFonts = null;
export function ferroQueryLocalFonts(done) {
    if (typeof globalThis.queryLocalFonts !== "function") { done(false); return; }
    globalThis.queryLocalFonts().then((fonts) => {
        localFonts = new Map();
        for (const font of fonts) {
            localFonts.set(font.fullName.toLowerCase(), font);
            localFonts.set(font.postscriptName.toLowerCase(), font);
        }
        done(true);
    }).catch(() => done(false));
}
export function ferroHasLocalFont(name) {
    return localFonts !== null && localFonts.has(name.toLowerCase());
}
export function ferroReadLocalFont(name, maxSize, done) {
    const font = localFonts?.get(name.toLowerCase());
    if (!font) { done(undefined, 1); return; }
    font.blob().then(async (blob) => {
        if (blob.size > maxSize) { done(undefined, 3); return; }
        done(new Uint8Array(await blob.arrayBuffer()), 0);
    }).catch(() => done(undefined, 2));
}
