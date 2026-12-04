'use strict';

/**
 * ADR-2228 — the trajectory corpus must be fit to analyse.
 *
 * Four recorder defects were measured on the live sidecar (2026-12-02) before
 * this test was written; each block below pins the fix:
 *
 *   1. 63% of `trajectory_steps.action` values began with `cd` because
 *      commandPattern() took the first token of `cd /x && <real command>`.
 *   2. 30% of failed Bash calls in a sample of 80 transcripts were the harness
 *      injecting "[Tool result missing due to internal error]", graded as a
 *      command failure (quality 0.0).
 *   3. A failed Bash call's `toolUseResult` is a string or null, never an object,
 *      so its error text never reached the failure classifier (100% `unmapped`).
 *   4. A literal NUL in a command made `result::jsonb` fail for 23 rows.
 *
 * Everything here is pure: no Postgres, no transcript file.
 */

const util = require('../../config/hooks/lib/trajectory-util.cjs');
const taxonomy = require('../../management-api/lib/failure-taxonomy.js');

describe('commandPattern skips leading `cd <dir> &&` so the verb is the real command (ADR-2228 D1)', () => {
  const cases = [
    ['cd /x && grep -rn foo src', 'grep [args:2 flags:1]'],
    ['cd "my dir" && npm test', 'npm test [args:1 flags:0]'],
    ["cd '/a b' ; git status", 'git status [args:1 flags:0]'],
    ['cd a && cd b && ls -la', 'ls [args:0 flags:1]'],
    ['cd $(git rev-parse --show-toplevel) && make test', 'make test [args:1 flags:0]'],
    ['cd /x && FOO=bar python3 run.py --fast', 'python3 [args:1 flags:1]'],
    ['cd /x && cat a.txt | head -5', 'cat [args:3 flags:1 pipe]'],
  ];
  test.each(cases)('%s → %s', (command, expected) => {
    expect(util.commandPattern(command)).toBe(expected);
  });

  test('environment preludes are skipped too: `export`/assignment-only segments are not the action', () => {
    expect(util.commandPattern('cd /x && export A=1 B="x y" && make test')).toBe('make test [args:1 flags:0]');
    expect(util.commandPattern('FOO=/tmp/x && ls -la')).toBe('ls [args:0 flags:1]');
    expect(util.commandPattern('export A=1; python3 a.py')).toBe('python3 [args:1 flags:0]');
    expect(util.commandPattern('cd /x && V=$(pwd) && node run.js')).toBe('node [args:1 flags:0]');
  });

  test('an env assignment that prefixes ONE command is not a prelude (unchanged vocabulary)', () => {
    expect(util.commandPattern('FOO=bar make test')).toBe('make test [args:1 flags:0]');
  });

  test('a lone `export` / assignment keeps its label (nothing to skip to)', () => {
    expect(util.commandPattern('export A=1')).toBe('export [args:1 flags:0]');
  });

  test('a command with NO prelude is byte-identical to the legacy vocabulary, line continuations included', () => {
    const cmds = ['grep foo \\\n  bar', 'git status', 'ls -la | head', 'echo a && echo b', 'FOO=bar make test'];
    for (const c of cmds) expect(util.commandPattern(c)).toBe(util.commandPatternLegacy(c));
  });

  test('a backslash-newline continuation is whitespace, never the verb', () => {
    expect(util.commandPattern('cd /a && \\\n  ls -la')).toBe('ls [args:0 flags:1]');
  });

  test('a lone `cd` is still `cd` (nothing to skip to)', () => {
    expect(util.commandPattern('cd /tmp')).toBe('cd [args:1 flags:0]');
    expect(util.commandPattern('cd /tmp && ')).toBe('cd [args:2 flags:0 chain]');
  });

  test('`cd x || exit 1` keeps its head: the `||` branch is not a prefix to skip', () => {
    expect(util.commandPattern('cd /x || exit 1')).toMatch(/^cd \[/);
  });

  test('commands without a leading cd are byte-identical to the pre-ADR vocabulary', () => {
    // Pinned from rows already in trajectory_steps, so the backfill leaves them alone.
    expect(util.commandPattern('grep -rn foo src | head')).toBe('grep [args:4 flags:1 pipe]');
    expect(util.commandPattern('git status')).toBe('git status [args:1 flags:0]');
    expect(util.commandPattern('sed -i s/a/b/ f.txt')).toBe('sed [args:2 flags:1]');
    expect(util.commandPattern('cat file.txt')).toBe('cat [args:1 flags:0]');
  });

  test('a skipped cd never leaks its argument, and secrets stay out of the label', () => {
    const p = util.commandPattern('cd /home/secretuser/proj && curl -H "Authorization: Bearer abcdef0123456789abcdef" https://x.test');
    expect(p).toMatch(/^curl /);
    expect(p).not.toContain('secretuser');
    expect(p).not.toContain('abcdef0123456789');
  });

  test('the skip budget is bounded, so a pathological command cannot spin', () => {
    const cmd = `${'cd a && '.repeat(10)}ls`;
    expect(util.commandPattern(cmd)).toMatch(/^cd \[/);
  });
});

describe('commandPattern sees through wrappers to the command that ran (ADR-2228 D1)', () => {
  test.each([
    // a wait before the command is a prelude
    ['sleep 5 && curl -s http://x.test/health', 'curl [args:1 flags:1]'],
    ['sleep 0.5; ls -la', 'ls [args:0 flags:1]'],
    ['sleep 2m && git status', 'git status [args:1 flags:0]'],
    // timeout / nohup / env run ONE command: the wrapper and its own options are dropped
    ['timeout 30 npm test', 'npm test [args:1 flags:0]'],
    ['timeout -k 5 30s node run.js --fast', 'node [args:1 flags:1]'],
    ['timeout --signal=KILL --preserve-status 10 make build', 'make build [args:1 flags:0]'],
    ['nohup node server.js > out.log 2>&1 &', 'node [args:5 flags:0 redirect]'],
    ['env FOO=1 BAR="a b" python3 a.py', 'python3 [args:1 flags:0]'],
    ['env -i -u HOME PATH=/bin ls', 'ls [args:0 flags:0]'],
    // git global options sit before the sub-command and hid it
    ['git -C /some/repo status --short', 'git status [args:1 flags:1]'],
    ['git -C "/my repo" -c core.pager=cat --no-pager log -n 5', 'git log [args:2 flags:1]'],
    // they compose with each other and with preludes
    ['cd /x && sleep 3 && timeout 60 env CI=1 nohup git -C sub pull', 'git pull [args:1 flags:0]'],
  ])('%s -> %s', (command, expected) => {
    expect(util.commandPattern(command)).toBe(expected);
  });

  test('`git -C <dir> <sub>` gets the same label as `cd <dir> && git <sub>`', () => {
    expect(util.commandPattern('git -C /r commit -m x')).toBe(util.commandPattern('cd /r && git commit -m x'));
  });

  test('a wrapper with nothing to run keeps its own label', () => {
    for (const c of ['sleep 5', 'sleep 5 && ', 'timeout 30', 'nohup', 'env', 'env | grep PATH', 'env FOO=1', 'env A=1 B=2', 'git -C /r']) {
      expect(util.commandPattern(c)).toBe(util.commandPatternLegacy(c));
    }
  });

  test('never null where the legacy vocabulary had a label', () => {
    for (const c of ['env A=1 B=2', 'timeout 5 A=1', 'nohup X=1']) {
      expect(util.commandPattern(c)).not.toBeNull();
    }
  });

  test('a wrapper option the rule does not know leaves the command alone', () => {
    expect(util.commandPattern('timeout --weird 30 ls')).toMatch(/^timeout \[/);
    expect(util.commandPattern('sleep $N && ls')).toMatch(/^sleep \[/);
  });

  test('`sleep N || cmd` keeps its head, like `cd x || …`', () => {
    expect(util.commandPattern('sleep 5 || echo interrupted')).toMatch(/^sleep \[/);
  });

  test('a quoted or escaped assignment value never becomes the verb (I10): the value is consumed whole or nothing is skipped', () => {
    expect(util.commandPattern('cd /x && TOKEN="abc def" curl x')).toBe('curl [args:1 flags:0]');
    expect(util.commandPattern("cd /x && API_KEY='sk live 123' deploy now")).toBe('deploy [args:1 flags:0]');
    expect(util.commandPattern('cd /x && FOO="bar baz qux" ./run.sh a')).toBe('run.sh [args:1 flags:0]');
    expect(util.commandPattern('env MSG="say \\"hi there\\"" cmd')).toBe('cmd [args:0 flags:0]');
    // an escaped space cannot be parsed by a regex: nothing is skipped, the legacy label stands
    for (const c of ['env API_KEY=correct\\ horse\\ battery ls', 'git -C /my\\ repo status', 'cd /my\\ dir && ls']) {
      expect(util.commandPattern(c)).toBe(util.commandPatternLegacy(c));
    }
    expect(util.commandPattern('git -c user.name="Claude Code" commit -m x')).toBe('git commit [args:2 flags:1]');
  });

  test('a skip that would leave an operator, a redirection or a flag as the verb is not taken', () => {
    for (const c of ['env FOO=1 | grep x', 'env FOO=1 > out.txt', 'env FOO=1 -- cmd', 'env FOO=1 2>/dev/null',
      'timeout 5 FOO=1 | x', 'nohup 2>&1 ls', 'cd /x && | ls', 'cd /x && "$BIN" run', 'sleep 1 && (a; b)']) {
      expect(util.commandPattern(c)).toBe(util.commandPatternLegacy(c));
    }
  });

  test('pathological repeats are matched in linear time: the hook cannot hang on a crafted command', () => {
    const cases = [
      `${'A="x" '.repeat(600)}ls`, `${"A='x' ".repeat(600)}ls`, `${'A=$(x) '.repeat(600)}ls`,
      `git ${'-C "a" '.repeat(500)}-x`, `env ${'A="x" '.repeat(600)}| x`, `${'cd "a" && '.repeat(400)}`,
      `timeout ${'-k 5 '.repeat(800)}x`, `cd ${'"a"'.repeat(1300)}`,
    ];
    const t0 = Date.now();
    for (const c of cases) util.commandPattern(c);
    expect(Date.now() - t0).toBeLessThan(500);
  });

  test('a skipped wrapper never leaks its arguments', () => {
    const p = util.commandPattern('env API_TOKEN=abcdef0123456789abcdef git -C /home/secretuser/proj push');
    expect(p).toBe('git push [args:1 flags:0]');
  });
});

describe('gradeResult refuses to grade a harness-injected non-result (ADR-2228 D2)', () => {
  const MISSING = '[Tool result missing due to internal error]';

  test('is_error=true with the harness marker is undetermined, not a command failure', () => {
    expect(util.gradeResult(true, undefined, false, MISSING)).toBeNull();
    expect(util.gradeResult(true, undefined, false, [{ type: 'text', text: MISSING }])).toBeNull();
  });

  test('a real failure with content is still a failure; absent content changes nothing', () => {
    expect(util.gradeResult(true, '', false, 'Exit code 1\nls: cannot access x')).toEqual(
      { success: false, quality: 0.0, signal: 'transcript-is_error' });
    expect(util.gradeResult(true, '', false)).toEqual(
      { success: false, quality: 0.0, signal: 'transcript-is_error' });
  });

  test('the marker only counts at the start: output that merely quotes it is graded normally', () => {
    expect(util.gradeResult(false, '', false, `echo said: ${MISSING}`)).toEqual(
      { success: true, quality: 1.0, signal: 'transcript-is_error' });
  });
});

describe('resultText normalises a tool_result content value (ADR-2228 D3)', () => {
  test('string, block array and junk', () => {
    expect(util.resultText('abc')).toBe('abc');
    expect(util.resultText([{ type: 'text', text: 'a' }, { type: 'image' }, { type: 'text', text: 'b' }])).toBe('a\nb');
    expect(util.resultText(undefined)).toBe('');
    expect(util.resultText(42)).toBe('');
  });
});

describe('classifyShellError names the failure in a closed vocabulary (ADR-2228 D3)', () => {
  const cases = [
    ['Exit code 127\nbash: foo: command not found', 'command-not-found'],
    ['Exit code 2\nls: cannot access /x: No such file or directory', 'no-such-file'],
    ['Exit code 1\nPermission denied (publickey).', 'permission'],
    ['Exit code 2\nusage: git foo [-h]\nunknown option --bar', 'syntax-or-usage'],
    ['Exit code 124\nrequest timed out after 30s', 'timeout'],
    ['Exit code 6\ncurl: (6) Could not resolve host: x.test', 'network'],
    ['Exit code 1\nERROR:  relation "x" does not exist', 'db-error'],
    ['Exit code 1\nTraceback (most recent call last):\n  File "a.py"\nValueError: bad', 'python-exception'],
    ['Exit code 1\n', 'nonzero-silent'],
    ['Exit code 3', 'nonzero-silent'],
    ['Exit code 1\nsomething entirely novel happened', 'unclassified'],
    ['<tool_use_error>Sibling tool call errored</tool_use_error>', 'not-executed-tool-input'],
    ['Permission for this command was denied by a hook', 'not-executed-permission'],
    ["The user doesn't want to proceed with this tool use.", 'not-executed-user-rejected'],
    // Harness refusals in the wordings found in real transcripts (EXP-stuck-sessions-2026-12-04).
    ["grep from '/home/x/.env' was blocked by a deny rule.", 'not-executed-permission'],
    ['This Bash command contains multiple operations. The following part requires approval: cd /x && grep y z', 'not-executed-permission'],
    ['This command changes directory before running a version-control command, which can pick up untrusted hooks', 'not-executed-permission'],
    ['This command requires approval', 'not-executed-permission'],
    ['sed command requires approval (contains potentially dangerous operations)', 'not-executed-permission'],
    ["mkdir in '/tmp/x' needs approval. The path is outside the working directory.", 'not-executed-permission'],
    ["A nested command in this command can't be checked before it runs", 'not-executed-permission'],
    ['Exit code 2\n/bin/bash: eval: line 1: unexpected EOF while looking for matching `"\'', 'syntax-or-usage'],
    ["Exit code 127\nfish: Unsupported use of '='. In fish, please use 'set D x'.", 'syntax-or-usage'],
    ['Exit code 127\n/nix/store/abc-rsync-3.5.0/bin/rsync', 'command-not-found'],
    ['Exit code 124\npartial output before the deadline', 'timeout'],
    // The repository's own state, in the wordings measured in EXP-stuck-sessions-2026-12-04.
    ["Exit code 128\nAuthor identity unknown\n\n*** Please tell me who you are.\nfatal: unable to auto-detect email address (got 'u@h.(none)')", 'git-state'],
    ["Exit code 128\nfatal: Unable to create '/r/.git/index.lock': File exists.", 'git-state'],
    ['Exit code 128\nfatal: Needed a single revision', 'git-state'],
    ['Exit code 128\nfatal: not a git repository (or any parent up to mount point /home)', 'git-state'],
    ["Exit code 1\nnode:internal/modules/esm/resolve:1\nError [ERR_MODULE_NOT_FOUND]: Cannot find package 'nostr-tools' imported from /x.mjs", 'no-such-file'],
    ['Exit code 2\nugrep: error: error at position 654\n exceeds complexity limits', 'syntax-or-usage'],
  ];
  test.each(cases)('%j → %s', (text, expected) => {
    expect(util.classifyShellError(text)).toBe(expected);
  });

  test('a command that ran and printed refusal-like words is not a harness refusal', () => {
    // The refusal wordings count only as the first line of a call that has no exit code.
    expect(util.classifyShellError('Exit code 1\nThis command requires approval')).toBe('unclassified');
    expect(util.classifyShellError("Exit code 1\nnote: grep from '/x' was blocked by a deny rule.")).toBe('unclassified');
    expect(util.classifyShellError('report: this command requires approval from ops')).toBe('unclassified');
  });

  test('a refusal is still recognised after leading whitespace', () => {
    expect(util.classifyShellError('\n  This command requires approval')).toBe('not-executed-permission');
  });

  test('an unexpected EOF outside a shell quote is not a syntax error', () => {
    expect(util.classifyShellError('Exit code 128\ncurl: (56) Recv failure: Connection reset by peer\nfatal: unexpected EOF')).toBe('network');
    expect(util.classifyShellError('Exit code 2\ntar: Unexpected EOF in archive')).toBe('unclassified');
    expect(util.classifyShellError('Exit code 1\nGet "https://x/y": unexpected EOF')).toBe('unclassified');
  });

  test('git-state is the last rule, so a git line naming a more specific failure keeps that class', () => {
    expect(util.classifyShellError("Exit code 128\nfatal: unable to access 'https://x/': Could not resolve host: x")).toBe('network');
    expect(util.classifyShellError("Exit code 128\nfatal: could not open '/x/y' for reading: No such file or directory")).toBe('no-such-file');
    expect(util.classifyShellError("Exit code 128\nfatal: cannot create directory at 'x': Permission denied")).toBe('permission');
    // `fatal:` counts only at the start of a line.
    expect(util.classifyShellError('Exit code 1\nlog: a non-fatal: warning')).toBe('unclassified');
  });

  test('a failing test run that names a missing module is still a test failure', () => {
    expect(util.classifyShellError("Exit code 1\nFAIL tests/a.test.js\n  Cannot find module './x' from 'a.test.js'")).toBe('test-or-build-fail');
    expect(util.classifyShellError("Exit code 1\nnpm ERR! Cannot find module 'x'")).toBe('test-or-build-fail');
  });

  test('an exit code names the class only when the text matched no rule', () => {
    expect(util.classifyShellError('Exit code 127\npython3: can\'t open file \'/x.py\'')).toBe('no-such-file');
    expect(util.classifyShellError('Exit code 124\nTraceback (most recent call last):\nValueError: x')).toBe('python-exception');
    expect(util.classifyShellError('Exit code 127')).toBe('nonzero-silent');
    expect(util.classifyShellError('Exit code 1\nplain output')).toBe('unclassified');
  });

  test('a permission failure that mentions "cannot access" is a permission failure, not a missing file', () => {
    expect(util.classifyShellError('Exit code 2\nls: cannot access /root/x: Permission denied')).toBe('permission');
    expect(util.classifyShellError('Exit code 2\nls: cannot access /nope: No such file or directory')).toBe('no-such-file');
  });

  test('the first matching class wins: a Python FileNotFoundError is a missing file, not just an exception', () => {
    expect(util.classifyShellError('Exit code 1\nTraceback (most recent call last):\nFileNotFoundError: [Errno 2] No such file or directory: \'x\'')).toBe('no-such-file');
  });

  test('every value is in the closed set, and junk input is unclassified, never a throw', () => {
    for (const t of [undefined, null, 5, {}, '', 'x'.repeat(100000)]) {
      expect(util.ERROR_CLASSES).toContain(util.classifyShellError(t));
    }
  });

  test('only a class label is ever returned: no fragment of the input leaks', () => {
    const c = util.classifyShellError('Exit code 1\nrm: cannot remove /home/secretuser/key: No such file or directory');
    expect(c).toBe('no-such-file');
    expect(c).not.toContain('secretuser');
  });
});

describe('classifyShellError does not over-claim (ADR-2228 D3)', () => {
  test('a build tool that prints `ERROR:` is not a database error', () => {
    expect(util.classifyShellError('Exit code 1\nERROR: failed to solve: process "/bin/sh -c npm ci" did not complete')).not.toBe('db-error');
    expect(util.classifyShellError('Exit code 1\nERROR:  relation "foo" does not exist')).toBe('db-error');
    expect(util.classifyShellError('Exit code 2\npsql: error: connection to server failed')).toBe('db-error');
  });
  test('only curl transport errors are network; an HTTP status or a bad URL is not', () => {
    expect(util.classifyShellError('Exit code 7\ncurl: (7) Failed to open socket')).toBe('network');
    expect(util.classifyShellError('Exit code 28\ncurl: (28) Operation too slow')).toBe('timeout');
    expect(util.classifyShellError('Exit code 22\ncurl: (22) The requested URL returned error: 404')).toBe('unclassified');
    expect(util.classifyShellError('Exit code 3\ncurl: (3) URL rejected: Malformed input')).toBe('unclassified');
  });
  test('a failing test run that mentions a timeout setting is a test failure', () => {
    expect(util.classifyShellError('Exit code 1\nTests: 2 failed, 5 passed\n  testTimeout: 5000 timed out')).toBe('test-or-build-fail');
    expect(util.classifyShellError('Exit code 124\nCommand timed out after 2m')).toBe('timeout');
  });
});

describe('MAST classify() stays honest once it is finally fed text (ADR-2228 D3)', () => {
  test('a generic shell failure is still unmapped; a genuine permission signal maps', () => {
    expect(taxonomy.classify({ stderr: 'Exit code 1\nNo such file or directory' })).toBe('unmapped');
    expect(taxonomy.classify({ stderr: 'Exit code 1\nbash: x: Permission denied' })).toBe('FM-1.2');
  });
});

describe('stripNul keeps the persisted command castable to jsonb (ADR-2228 D4)', () => {
  test('removes NUL bytes and leaves everything else alone', () => {
    expect(util.stripNul('a\u0000b')).toBe('ab');
    expect(util.stripNul('plain')).toBe('plain');
    expect(util.stripNul(null)).toBeNull();
  });

  test('a JSON.stringify of a stripped command contains no \\u0000 escape', () => {
    expect(JSON.stringify({ command: util.stripNul('x\u0000y') })).not.toContain('\\u0000');
  });
});
