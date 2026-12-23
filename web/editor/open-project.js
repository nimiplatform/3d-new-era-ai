// Local-first project opener for 3D New Era AI WASM editor.
// Loads the bundled ./demo.newera sample house by default or a same-origin ?project= URL
// without external relay or third-party account redirects.

export const SIGNED = "signed";

/**
 * Fetches the initial project bytes for the browser editor.
 *
 * @param {string} href the page's own address
 * @param {typeof fetch} get the fetch implementation
 */
export async function openProject(href, get = fetch) {
  const page = new URL(href);
  const params = page.searchParams;
  const requested = params.get("project");
  let url = "./demo.newera";
  if (requested) {
    try {
      const resolved = new URL(requested, page);
      if (resolved.origin === page.origin) {
        url = resolved.href;
      }
    } catch (_) {
      url = "./demo.newera";
    }
  }
  let response;
  try {
    response = await get(url, { credentials: "same-origin" });
  } catch (_) {
    return { name: null, bytes: null, updated: null };
  }
  if (!response.ok) return { name: null, bytes: null, updated: null };
  const bytes = new Uint8Array(await response.arrayBuffer());
  const saved = /filename="([^"]+)"/.exec(response.headers.get("content-disposition") ?? "");
  const name = saved ? saved[1] : decodeURIComponent(url.split("/").pop() || "demo.newera");
  return { name, bytes, updated: null };
}
