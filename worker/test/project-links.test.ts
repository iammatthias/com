import { afterEach, describe, expect, test } from "bun:test";
import { projectLinks, withoutLinkRow } from "../src/lib/project-links";
import { resolveAppRoute } from "../src/lib/app-route";
import { renderRoute } from "../src/lib/ssr";
import { collection, entry, restoreFetch, serveFarfield } from "./farfield-stub";
import { ATPROTO_META, BUDDYDEX_BODY, BUDDYDEX_META } from "./project-links.fixtures";

afterEach(restoreFetch);

describe("projectLinks", () => {
    test("a live site becomes the button and the list runs in the fixed kind order", () => {
        expect(projectLinks(BUDDYDEX_META)).toEqual({
            cta: { kind: "live", href: "https://buddydex.fun/", text: "Open buddydex.fun" },
            groups: [
                {
                    links: [
                        { kind: "live", href: "https://buddydex.fun/", destination: "buddydex.fun" },
                        { kind: "source", href: "https://github.com/iammatthias/buddydex", destination: "GitHub" },
                        { kind: "package", href: "https://www.npmjs.com/package/buddydex", destination: "npm" },
                    ],
                },
            ],
        });
    });

    test("a cta that points at code gets no button", () => {
        const links = projectLinks({ links: [{ kind: "source", url: "https://github.com/iammatthias/styx" }], cta: 0 });
        expect(links?.cta).toBeUndefined();
        expect(links?.groups[0].links[0].destination).toBe("GitHub");
    });

    test("a label replaces the button's text, and an app or demo gets its own verb", () => {
        expect(projectLinks({ links: [{ kind: "live", url: "https://styx.example", label: "Try it" }], cta: 0 })?.cta?.text).toBe("Try it");
        expect(projectLinks({ links: [{ kind: "app", url: "https://sideload.example/x" }], cta: 0 })?.cta?.text).toBe("Get the app");
        expect(projectLinks({ links: [{ kind: "demo", url: "https://demo.example" }], cta: 0 })?.cta?.text).toBe("Try the demo");
    });

    test("several projects group by name, projects with something to use first, and never get a button", () => {
        const links = projectLinks(ATPROTO_META);
        expect(links?.cta).toBeUndefined();
        expect(links?.groups.map((g) => [g.project, g.links.map((l) => l.kind)])).toEqual([
            ["Sonde", ["live", "source"]],
            ["atproto-wc", ["live", "source", "package"]],
            ["Nimbus", ["source"]],
        ]);
    });

    test("no meta, no links, and malformed rows give nothing to show", () => {
        expect(projectLinks(undefined)).toBeUndefined();
        expect(projectLinks({ _extra: { status: "paused" } })).toBeUndefined();
        expect(projectLinks({ links: [] })).toBeUndefined();
        expect(projectLinks({ links: [{ kind: "zine", url: "https://x.example" }, { kind: "live", url: "javascript:alert(1)" }] })).toBeUndefined();
    });
});

describe("withoutLinkRow", () => {
    test("drops the paragraph that only repeats the meta links and keeps every other link", () => {
        const links = projectLinks(BUDDYDEX_META)!;
        expect(withoutLinkRow(BUDDYDEX_BODY, links)).toBe(
            "![](https://blobs.farfield.systems/blobs/bafkreiaghtpei6oudr2froeg24hkjaw5gpaah667m5kely5l6yhwiv6fxi)\n\n" +
                "Gotta hash them all. More is [here](https://iammatthias.com/posts/1775137360175-i-got-a-common-turtle).",
        );
    });

    test("keeps a row that links somewhere the meta does not", () => {
        const links = projectLinks({ links: [{ kind: "source", url: "https://github.com/iammatthias/buddydex" }] })!;
        const body = "[REPO](https://github.com/iammatthias/buddydex) [NPM](https://www.npmjs.com/package/buddydex)\n\nText.";
        expect(withoutLinkRow(body, links)).toBe(body);
    });
});

function site() {
    return serveFarfield({
        collections: [collection("experiments", "Experiments")],
        entries: [
            entry({
                collection: "experiments",
                slug: "1789660275000-buddydex",
                cid: "bafyexpbuddydex",
                title: "Buddydex",
                body: BUDDYDEX_BODY,
                publishedAt: "2026-09-20T05:15:21Z",
                meta: BUDDYDEX_META,
            }),
            entry({
                collection: "experiments",
                slug: "1789407119000-styx",
                cid: "bafyexpstyx",
                title: "Styx",
                body: "[REPO](https://github.com/iammatthias/styx)\n\nA library of agent souls.",
                publishedAt: "2026-09-20T05:15:00Z",
            }),
        ],
    });
}

describe("experiment documents", () => {
    test("with meta, the route carries the links and the body loses its link row", async () => {
        site();
        const route = await resolveAppRoute("/experiments/1789660275000-buddydex");
        if (route.kind !== "doc") throw new Error(`got ${route.kind}`);
        expect(route.doc.links?.cta?.text).toBe("Open buddydex.fun");
        expect(route.doc.markdown).not.toContain("[REPO]");
        const page = await renderRoute(route, "/experiments/1789660275000-buddydex");
        expect(page.main).toContain('<p class="cta"><a href="https://buddydex.fun/">Open buddydex.fun</a></p>');
        expect(page.main).toContain('<dt>Package</dt><dd><a href="https://www.npmjs.com/package/buddydex">npm</a></dd>');
        expect(page.main).not.toContain(">REPO<");
    });

    test("without meta, the body keeps today's link row and no links section is drawn", async () => {
        site();
        const route = await resolveAppRoute("/experiments/1789407119000-styx");
        if (route.kind !== "doc") throw new Error(`got ${route.kind}`);
        expect(route.doc.links).toBeUndefined();
        expect(route.doc.markdown).toContain("[REPO](https://github.com/iammatthias/styx)");
        const page = await renderRoute(route, "/experiments/1789407119000-styx");
        expect(page.main).toContain(">REPO<");
        expect(page.main).not.toContain("doc-links");
    });
});

describe("the app's fixtures", () => {
    test("doc-links and doc-links-projects are what the route gives today", async () => {
        serveFarfield({
            collections: [collection("experiments", "Experiments")],
            entries: [
                entry({ collection: "experiments", slug: "1789660275000-buddydex", cid: "bafyexpbuddydex", title: "Buddydex", excerpt: "BuddyDex brute-forces the hashing behind Claude Code's April Fools' buddies.", body: BUDDYDEX_BODY, publishedAt: "2026-09-20T05:15:21Z", meta: BUDDYDEX_META }),
                entry({ collection: "experiments", slug: "1789491418000-atproto", cid: "bafyexpatproto", title: "AtProto", excerpt: "Three ATProto tools: Nimbus, Sonde and atproto-wc.", body: "Three tools.", publishedAt: "2026-09-20T05:15:08Z", meta: ATPROTO_META }),
            ],
        });
        for (const [name, path] of [["doc-links", "/experiments/1789660275000-buddydex"], ["doc-links-projects", "/experiments/1789491418000-atproto"]]) {
            const file = Bun.file(`${import.meta.dir}/../fixtures/app-api/${name}.json`);
            const route = JSON.parse(JSON.stringify(await resolveAppRoute(path)));
            if (process.env.UPDATE_FIXTURES) await Bun.write(file, JSON.stringify(route, null, 2) + "\n");
            expect(route).toEqual(await file.json());
        }
    });
});
