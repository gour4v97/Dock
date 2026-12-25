const FUNCTIONS: Record<string, (x: number) => number> = {
  sqrt: Math.sqrt,
  abs: Math.abs,
  round: Math.round,
  floor: Math.floor,
  ceil: Math.ceil,
  sin: Math.sin,
  cos: Math.cos,
  tan: Math.tan,
  ln: Math.log,
  log: Math.log10
};
const CONSTANTS: Record<string, number> = { pi: Math.PI, e: Math.E };
const MAX_LENGTH = 200;

type Parsed = { value: number; hasOperator: boolean };

/** Recursive-descent parser; deliberately no eval. Throws on anything it doesn't know. */
function parse(source: string): Parsed {
  let pos = 0;
  let hasOperator = false;

  const skipSpace = () => {
    while (source[pos] === ' ') pos++;
  };
  const peek = () => {
    skipSpace();
    return source[pos] ?? '';
  };
  const take = (char: string) => {
    if (peek() !== char) return false;
    pos++;
    return true;
  };
  const expect = (char: string) => {
    if (!take(char)) throw new Error(`Expected ${char}`);
  };

  function sum(): number {
    let left = product();
    for (;;) {
      if (take('+')) left += product();
      else if (take('-')) left -= product();
      else return left;
      hasOperator = true;
    }
  }

  function product(): number {
    let left = unary();
    for (;;) {
      if (take('*')) left *= unary();
      else if (take('/')) left /= unary();
      else if (take('%')) left %= unary(); // a trailing % was already read as percent
      else return left;
      hasOperator = true;
    }
  }

  function unary(): number {
    if (take('-')) return -unary();
    if (take('+')) return unary();
    return power();
  }

  function power(): number {
    const base = percent();
    if (!take('^')) return base;
    hasOperator = true;
    return base ** unary();
  }

  // "20%" is 0.2, but "10 % 3" is a remainder.
  function percent(): number {
    let value = atom();
    while (peek() === '%' && !/^%\s*[\d.(a-z]/.test(source.slice(pos))) {
      pos++;
      hasOperator = true;
      value /= 100;
    }
    return value;
  }

  function atom(): number {
    if (take('(')) {
      const value = sum();
      expect(')');
      return value;
    }
    skipSpace();
    const rest = source.slice(pos);
    const number = /^(\d+\.?\d*|\.\d+)(e[+-]?\d+)?/.exec(rest);
    if (number) {
      pos += number[0].length;
      return Number(number[0]);
    }
    const word = /^[a-z]+/.exec(rest)?.[0];
    if (word && Object.hasOwn(CONSTANTS, word)) {
      pos += word.length;
      return CONSTANTS[word];
    }
    if (word && Object.hasOwn(FUNCTIONS, word)) {
      pos += word.length;
      expect('(');
      const value = FUNCTIONS[word](sum());
      expect(')');
      hasOperator = true;
      return value;
    }
    throw new Error('Expected a number');
  }

  const value = sum();
  if (peek() !== '') throw new Error('Unexpected text');
  return { value, hasOperator };
}

function format(value: number): string {
  // 12 significant digits hides float noise such as 0.1 + 0.2.
  const rounded = Number(value.toPrecision(12));
  return String(rounded === 0 ? 0 : rounded);
}

/**
 * Evaluate a query such as `= 2*(3+4)` or `2*(3+4)`. Without the leading `=` it
 * must contain an operator, so that typing a plain number still searches apps.
 */
export function calculate(query: string): string | null {
  const explicit = query.trimStart().startsWith('=');
  const source = query
    .trim()
    .replace(/^=/, '')
    .toLowerCase()
    .replace(/(\d),(?=\d{3}(?!\d))/g, '$1')
    .replace(/\*\*/g, '^')
    .replace(/×/g, '*')
    .replace(/÷/g, '/')
    .replace(/−/g, '-')
    .replace(/([\d)%])(\s*)x(?=\s*[\d.(-])/g, '$1$2*')
    .trim();
  if (!source || source.length > MAX_LENGTH) return null;

  try {
    const { value, hasOperator } = parse(source);
    if (!Number.isFinite(value) || (!explicit && !hasOperator)) return null;
    return format(value);
  } catch {
    return null;
  }
}
