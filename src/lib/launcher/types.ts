/** `hint` keeps the launcher open and shows a message; `query` keeps it open with new text. */
export type ActionResult = void | { hint: string } | { query: string };

/** A launcher result that a built-in provider runs, as opposed to an indexed app. */
export type ActionItem = {
  id: string;
  kind: 'action';
  name: string;
  subtitle: string;
  glyph: string;
  iconKey: string | null;
  matchIndices: number[];
  /** `top` results go above the apps, `bottom` ones below them, and `last` ones after those. */
  placement: 'top' | 'bottom' | 'last';
  /** When set, the first Enter only shows this text and a second one runs the action. */
  confirm?: string;
  run: () => Promise<ActionResult>;
  /** Shows the result in Explorer, for results that are files. */
  openLocation?: () => Promise<void>;
};

export type Provider = {
  /** Called each time the launcher opens, for data that has to be fresh. */
  onOpen?: () => Promise<void>;
  /** True when the query is meant for this provider only, so apps are not searched. */
  claims?: (query: string) => boolean;
  search: (query: string) => ActionItem[] | Promise<ActionItem[]>;
};
