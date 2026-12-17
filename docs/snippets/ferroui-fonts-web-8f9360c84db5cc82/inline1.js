
export function ferroFetchFont(url, maxSize, done) {
    let finished = false;
    const finish = (bytes, code) => { if (!finished) { finished = true; done(bytes, code); } };
    (async () => {
        const response = await fetch(url, { mode: "cors", credentials: "same-origin" });
        if (!response.ok) {
            finish(undefined, response.status === 404 || response.status === 410 ? 1 : 2);
            return;
        }
        if (Number(response.headers.get("Content-Length")) > maxSize) {
            await response.body?.cancel();
            finish(undefined, 3);
            return;
        }
        if (!response.body) {
            const whole = new Uint8Array(await response.arrayBuffer());
            finish(whole.length > maxSize ? undefined : whole, whole.length > maxSize ? 3 : 0);
            return;
        }
        const reader = response.body.getReader();
        const chunks = [];
        let total = 0;
        for (;;) {
            const { done: end, value } = await reader.read();
            if (end) break;
            total += value.length;
            if (total > maxSize) {
                await reader.cancel();
                finish(undefined, 3);
                return;
            }
            chunks.push(value);
        }
        const bytes = new Uint8Array(total);
        let at = 0;
        for (const chunk of chunks) {
            bytes.set(chunk, at);
            at += chunk.length;
        }
        finish(bytes, 0);
    })().catch(() => finish(undefined, 2));
}
