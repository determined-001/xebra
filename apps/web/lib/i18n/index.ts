import { type MessageCatalog, type MessageKey, en } from "./messages/en";

/**
 * Lightweight, zero-dependency i18n foundation for Next.js App Router.
 *
 * - Keeps static generation and `revalidate` intact (no per-request header/cookie opt-out).
 * - English URLs stay unprefixed at `/`; additional locales use `/<locale>/...`.
 * - Every key is typed against `en` and falls back to English automatically.
 */
export const DEFAULT_LOCALE = "en" as const;
export const SUPPORTED_LOCALES = ["en", "es", "pt-BR"] as const;
export type Locale = (typeof SUPPORTED_LOCALES)[number];

export const CATALOGS: Record<Locale, MessageCatalog> = {
  en,
  es: {},
  "pt-BR": {},
};

/** Resolves an arbitrary locale string to a supported `Locale`, defaulting to `"en"`. */
export function resolveLocale(input: string | null | undefined): Locale {
  if (!input) return DEFAULT_LOCALE;
  const trimmed = input.trim();
  if ((SUPPORTED_LOCALES as readonly string[]).includes(trimmed)) {
    return trimmed as Locale;
  }
  const lower = trimmed.toLowerCase();
  if (lower.startsWith("es")) return "es";
  if (lower.startsWith("pt")) return "pt-BR";
  return DEFAULT_LOCALE;
}

/** Prefixes a path for non-English locales while leaving English URLs unchanged. */
export function localeHref(path: string, locale: Locale = DEFAULT_LOCALE): string {
  const clean = path.startsWith("/") ? path : `/${path}`;
  return locale === DEFAULT_LOCALE ? clean : `/${locale}${clean}`;
}

/**
 * Looks up a typed message key for `locale`, falling back to English when missing. `{name}` in a
 * message is replaced by `vars.name`, so a sentence is translated whole rather than glued together.
 */
export function t(
  key: MessageKey,
  locale: Locale = DEFAULT_LOCALE,
  vars?: Record<string, string>,
): string {
  const message: string = CATALOGS[locale]?.[key] ?? en[key];
  if (!vars) return message;
  return message.replace(/\{(\w+)\}/g, (whole, name: string) => vars[name] ?? whole);
}

export type { MessageKey };
