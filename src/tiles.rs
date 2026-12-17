//! Bing road tiles, as Uno's MapPage draws with Mapsui
//! (`KnownTileSources.Create(KnownTileSource.BingRoads)`): BruTile 6.0's address for them,
//! fetched over the network and kept for the life of the app.
//!
//! The download is FerroUI's web-font fetcher, the one byte fetcher it has for the desktop
//! (`ureq` on a worker thread) and the browser (`fetch()`); its result comes back on the UI
//! thread, where the image is decoded.

use ferroui_base::media::imaging::Bitmap;
use ferroui_base::media::IImage;
use ferroui_fonts_web::{DefaultFontFaceFetcher, FontFetchOptions, IFontFaceFetcher};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

/// A tile: its zoom level, column and row.
pub type TileKey = (u8, u32, u32);

enum Tile {
    Loading,
    Ready(Rc<dyn IImage>),
    Failed,
}

thread_local! {
    static TILES: RefCell<HashMap<TileKey, Tile>> = RefCell::new(HashMap::new());
}

/// Bing's quadkey of a tile: a digit a level, from the top.
fn quadkey((z, x, y): TileKey) -> String {
    (1..=z)
        .rev()
        .map(|level| {
            let mask = 1 << (level - 1);
            char::from(b'0' + u8::from(x & mask != 0) + 2 * u8::from(y & mask != 0))
        })
        .collect()
}

/// BruTile 6.0's BingRoads address, with no key, spread over four of Bing's servers.
pub fn url(key: TileKey) -> String {
    format!("https://t{}.tiles.virtualearth.net/tiles/r{}.jpeg?g=517&token=", (key.1 + key.2) % 4, quadkey(key))
}

/// The tile's image when it is in, starting its download otherwise; `arrived` runs (on the UI
/// thread) once the download ends, either way.
pub fn get(key: TileKey, arrived: impl FnOnce() + 'static) -> Option<Rc<dyn IImage>> {
    let known = TILES.with(|t| match t.borrow().get(&key) {
        Some(Tile::Ready(image)) => Some(Some(image.clone())),
        Some(_) => Some(None),
        None => None,
    });
    if let Some(image) = known {
        return image;
    }
    TILES.with(|t| t.borrow_mut().insert(key, Tile::Loading));
    let fetcher = DefaultFontFaceFetcher::new(FontFetchOptions {
        max_size: 1 << 20,
        timeout: Duration::from_secs(20),
        ..Default::default()
    });
    fetcher.fetch(
        &url(key),
        Box::new(move |result| {
            let tile = result
                .map_err(|e| eprintln!("tile {key:?}: {e:?}"))
                .ok()
                .and_then(|bytes| Bitmap::from_stream(&mut std::io::Cursor::new(bytes)).ok())
                .map_or(Tile::Failed, |bitmap| Tile::Ready(Rc::new(bitmap)));
            TILES.with(|t| t.borrow_mut().insert(key, tile));
            arrived();
        }),
    );
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quadkeys_are_bings() {
        // Bing's own example: tile (3, 5) at level 3 is "213".
        assert_eq!(quadkey((3, 3, 5)), "213");
        assert_eq!(url((1, 1, 0)), "https://t1.tiles.virtualearth.net/tiles/r1.jpeg?g=517&token=");
    }
}
