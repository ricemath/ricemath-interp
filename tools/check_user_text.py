"""Check that the text a user reads has no words from the work on the library.

Standard library only. Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "INTERP-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a word that starts with "INTERP-".

Checked text: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note) and the
doc comments of src/. Not checked: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ and docs/sources/ (COBOL names such as RM-...-OK are real names there).
The key "row:" of a spec file is not checked: no page shows it.

Usage: python3 -I tools/check_user_text.py [repo-root]
       python3 -I tools/check_user_text.py --self-test
"""

import os
import re
import sys

# Work notes in docs/ that no page links to. Each entry is a path relative to the repository
# root with the reason it is not a user page. Empty until audited.
WORK_NOTES = {}

CITATION_FIELD = re.compile(r'^\s*(?:-\s+)?(source|via|read|locator|note):(.*)$')

PATTERNS = [
    (re.compile(r'\bplan rows?\b', re.IGNORECASE), 'plan row'),
    (re.compile(r'\bINTERP(?:-[A-Z0-9]+){3,}'), 'task name'),
    (re.compile(r'\b(?:Row |task )[`(]*INTERP-'), 'row or task name'),
]


def violations_in_line(text):
    """Return a list of (kind, matched text) for one line of user text."""
    found = []
    for pattern, kind in PATTERNS:
        for match in pattern.finditer(text):
            found.append((kind, match.group(0)))
    return found


def _strip_code_blocks(lines):
    """Yield (line_number, text) for lines that are not in a fenced code block."""
    in_code = False
    for number, line in enumerate(lines, start=1):
        if line.lstrip().startswith('```'):
            in_code = not in_code
            continue
        if not in_code:
            yield number, line


def _check_lines(path, lines, problems, only_fields=None):
    for number, line in _strip_code_blocks(lines):
        if only_fields is not None:
            match = CITATION_FIELD.match(line)
            if not match or match.group(1) not in only_fields:
                continue
            line = match.group(2)
        for kind, text in violations_in_line(line):
            problems.append((path, number, kind, text))


def _read(path):
    with open(path, encoding='utf-8') as handle:
        return handle.read().splitlines()


def _files_under(root, rel_dir, suffixes):
    base = os.path.join(root, rel_dir)
    found = []
    if not os.path.isdir(base):
        return found
    for dirpath, _dirs, names in os.walk(base):
        for name in names:
            if name.endswith(suffixes):
                found.append(os.path.join(dirpath, name))
    return sorted(found)


def _add_item(items, root, rel, only_fields=None):
    full = os.path.join(root, rel)
    if os.path.isfile(full) and rel not in WORK_NOTES:
        items.append((rel, _read(full), only_fields))


def _collect_pages(root, items):
    """Add the user pages: the READMEs, the docs and the docs page folders."""
    _add_item(items, root, 'README.md')
    _add_item(items, root, 'CHANGELOG.md')
    for name in sorted(os.listdir(root)):
        if os.path.isfile(os.path.join(root, name, 'README.md')) and name not in ('cobol', 'docs'):
            _add_item(items, root, os.path.join(name, 'README.md'))
    docs = os.path.join(root, 'docs')
    if os.path.isdir(docs):
        for name in sorted(os.listdir(docs)):
            if name.endswith('.md'):
                _add_item(items, root, os.path.join('docs', name))
    for rel_dir in ('docs/pages', 'docs/guide', 'docs/validation'):
        for full in _files_under(root, rel_dir, ('.md', '.html', '.txt', '.yaml', '.json')):
            _add_item(items, root, os.path.relpath(full, root))


def _collect_spec_and_src(root, items):
    """Add the citation fields of spec/ and the doc comments of src/."""
    for full in _files_under(root, 'spec', ('.yaml',)):
        _add_item(items, root, os.path.relpath(full, root),
                  only_fields={'source', 'via', 'read', 'locator', 'note'})
    for full in _files_under(root, 'src', ('.rs',)):
        rel = os.path.relpath(full, root)
        lines = [line for line in _read(full) if line.lstrip().startswith(('///', '//!'))]
        if rel not in WORK_NOTES:
            items.append((rel, lines, 'doc-comment'))


def collect(root):
    """Return the list of (path, lines, only_fields) to check, paths relative to root."""
    items = []
    _collect_pages(root, items)
    _collect_spec_and_src(root, items)
    return items


def check(root):
    problems = []
    for rel, lines, only in collect(root):
        if only == 'doc-comment':
            for number, line in enumerate(lines, start=1):
                for kind, text in violations_in_line(line):
                    problems.append((rel, number, kind, text))
        elif only is None:
            _check_lines(rel, lines, problems)
        else:
            _check_lines(rel, lines, problems, only_fields=only)
    return problems


def self_test():
    failures = []

    def expect(label, text, want_kinds):
        got = [kind for kind, _ in violations_in_line(text)]
        if sorted(got) != sorted(want_kinds):
            failures.append(f'{label}: got {got!r}, want {want_kinds!r}')

    expect('plan row fails', 'the value is in the plan row of the work', ['plan row'])
    expect('plan rows fails', 'see the plan rows', ['plan row'])
    expect('task name fails', 'INTERP-AAA-RATIONAL-APPROXIMATION-RS', ['task name'])
    expect('row before task name fails', 'Row INTERP-PAGES-SAY', ['row or task name'])
    expect('task before task name fails', 'this task (INTERP-FLOATER-HORMANN-RATIONAL-RS)',
           ['row or task name', 'task name'])
    expect('COBOL name passes', 'call RM-ADD-OK and RM-SUB-OK', [])
    expect('plain words pass', 'Spline values and derivatives, see the user guide', [])

    if failures:
        for line in failures:
            print('check_user_text self-test: ' + line, file=sys.stderr)
        return 1
    print('check_user_text self-test: ok')
    return 0


def main(argv):
    if '--self-test' in argv:
        return self_test()
    root = argv[1] if len(argv) > 1 else os.path.join(os.path.dirname(__file__), '..')
    root = os.path.abspath(root)
    problems = check(root)
    for path, number, kind, text in problems:
        print(f'{path}:{number}: {kind}: {text}', file=sys.stderr)
    if problems:
        print(f'check_user_text: {len(problems)} problem(s)', file=sys.stderr)
        return 1
    print('check_user_text: ok')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
