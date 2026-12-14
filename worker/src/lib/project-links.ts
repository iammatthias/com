export const LINK_KINDS = ["live", "demo", "app", "source", "package", "docs", "paper"] as const;
export type LinkKind = (typeof LINK_KINDS)[number];

export const LINK_LABELS: Record<LinkKind, string> = {
    live: "Live site",
    demo: "Demo",
    app: "App",
    source: "Source",
    package: "Package",
    docs: "Docs",
    paper: "Paper",
};

const USABLE_NOW: ReadonlySet<LinkKind> = new Set(["live", "demo", "app"]);

const REGISTRIES: Record<string, string> = {
    "npmjs.com": "npm",
    "npmjs.org": "npm",
    "jsr.io": "JSR",
    "crates.io": "crates.io",
    "pypi.org": "PyPI",
    "rubygems.org": "RubyGems",
    "pkg.go.dev": "Go",
    "hex.pm": "Hex",
    "nuget.org": "NuGet",
};

const FORGES: Record<string, string> = {
    "github.com": "GitHub",
    "gitlab.com": "GitLab",
    "codeberg.org": "Codeberg",
    "tangled.sh": "Tangled",
    "tangled.org": "Tangled",
};

export interface AppLink {
    kind: LinkKind;
    href: string;
    destination: string;
}

export interface AppLinkGroup {
    project?: string;
    links: AppLink[];
}

export interface AppLinks {
    cta?: { kind: LinkKind; href: string; text: string };
    groups: AppLinkGroup[];
}

interface RawLink {
    kind: LinkKind;
    url: URL;
    label?: string;
    project?: string;
}

function host(url: URL): string {
    return url.hostname.replace(/^www\./, "");
}

function destination(link: RawLink): string {
    const h = host(link.url);
    switch (link.kind) {
        case "source":
            return FORGES[h] ?? h;
        case "package":
            return REGISTRIES[h] ?? h;
        default:
            return h;
    }
}

function ctaText(link: RawLink): string {
    if (link.label) return link.label;
    switch (link.kind) {
        case "app":
            return "Get the app";
        case "demo":
            return "Try the demo";
        default:
            return `Open ${host(link.url)}`;
    }
}

function text(v: unknown): string | undefined {
    return typeof v === "string" && v.trim() ? v.trim() : undefined;
}

function parseLink(v: unknown): RawLink | null {
    if (!v || typeof v !== "object") return null;
    const o = v as Record<string, unknown>;
    if (!LINK_KINDS.includes(o.kind as LinkKind) || typeof o.url !== "string") return null;
    let url: URL;
    try {
        url = new URL(o.url);
    } catch {
        return null;
    }
    if ((url.protocol !== "https:" && url.protocol !== "http:") || !url.hostname) return null;
    return { kind: o.kind as LinkKind, url, label: text(o.label), project: text(o.project) };
}

const rank = (k: LinkKind) => LINK_KINDS.indexOf(k);

export function projectLinks(meta: unknown): AppLinks | undefined {
    if (!meta || typeof meta !== "object") return undefined;
    const { links, cta } = meta as { links?: unknown; cta?: unknown };
    if (!Array.isArray(links)) return undefined;
    const raw = links.map(parseLink);
    const parsed = raw.filter((l): l is RawLink => l !== null);
    if (!parsed.length) return undefined;

    const byProject = new Map<string | undefined, RawLink[]>();
    for (const l of parsed) {
        byProject.set(l.project, [...(byProject.get(l.project) ?? []), l]);
    }
    const groups = [...byProject.entries()]
        .map(([project, ls]) => ({ project, ls: ls.sort((a, b) => rank(a.kind) - rank(b.kind)) }))
        .sort((a, b) => rank(a.ls[0].kind) - rank(b.ls[0].kind))
        .map(({ project, ls }): AppLinkGroup => ({
            ...(project && { project }),
            links: ls.map((l) => ({ kind: l.kind, href: l.url.href, destination: destination(l) })),
        }));

    const multiProject = groups.some((g) => g.project);
    const picked = Number.isInteger(cta) ? raw[cta as number] : null;
    const button = !multiProject && picked && USABLE_NOW.has(picked.kind) ? picked : null;
    return {
        ...(button && { cta: { kind: button.kind, href: button.url.href, text: ctaText(button) } }),
        groups,
    };
}

const MD_LINK = /\[[^\]]*\]\(\s*<?([^)\s>]+)>?(?:\s+"[^"]*")?\s*\)/g;

function sameTarget(a: string): string {
    try {
        const u = new URL(a);
        return `${host(u)}${u.pathname.replace(/\/+$/, "")}${u.search}`;
    } catch {
        return a;
    }
}

export function withoutLinkRow(body: string, links: AppLinks): string {
    const known = new Set(links.groups.flatMap((g) => g.links.map((l) => sameTarget(l.href))));
    const isRow = (para: string) => {
        const targets = [...para.matchAll(MD_LINK)].map((m) => sameTarget(m[1]));
        return (
            targets.length > 0 &&
            para.replace(MD_LINK, "").replace(/[\s\\·|•,]/g, "") === "" &&
            targets.every((t) => known.has(t))
        );
    };
    const parts = body.split(/(\n{2,})/);
    const kept: string[] = [];
    for (let i = 0; i < parts.length; i += 2) {
        if (isRow(parts[i])) continue;
        kept.push(parts[i], parts[i + 1] ?? "");
    }
    return kept.join("");
}
