// Small pieces of wording shared by the screens, kept here so they can be tested on their own.

/// How a field the importer was unsure of was found, as a phrase: "found by <rule>", or "not found in the file, so
/// <what was assumed>" when the rule says nothing was found ("not found; assumed").
export function provenanceText(rule: string | undefined | null): string {
  const r = (rule ?? '').trim();
  if (!r) return 'found by a guess';
  const m = /^not found;?\s*(.*)$/i.exec(r);
  if (m) return m[1] ? `not found in the file, so ${m[1]}` : 'not found in the file';
  return `found by ${r}`;
}

/// "1 minute", "12 minutes".
export function minutesText(n: number): string {
  return n === 1 ? '1 minute' : `${n} minutes`;
}

/// "1 question", "3 questions".
export function questionsText(n: number): string {
  return n === 1 ? '1 question' : `${n} questions`;
}

/// How many questions are typed in a block: a line starting with ☐ is an answer choice, and a line of underscores is
/// room to write an answer. The engine counts the same way (demographics.rs, count_questions).
export function typedQuestions(text: string): number {
  return text.split('\n').filter((l) => l.trim() && !l.trim().startsWith('☐') && !/^[_\s]+$/.test(l)).length;
}

/// Why a stem cannot start the name of a data column, or null when it can.
export function stemProblem(stem: string): string | null {
  return /^[A-Za-z][A-Za-z0-9_.]*$/.test(stem.trim()) ? null : 'Start with a letter, then use only letters, numbers, underscores and full stops.';
}

/// An item or a point label is one paragraph, shown in a box that wraps onto more lines as it grows: a pasted line
/// break becomes a space.
export function oneLine(text: string): string {
  return text.replace(/\s*[\r\n]+\s*/g, ' ');
}

/// Enter does not start a new line in a one-paragraph box.
export function keepOneLine(e: { key: string; preventDefault: () => void }): void {
  if (e.key === 'Enter') e.preventDefault();
}
