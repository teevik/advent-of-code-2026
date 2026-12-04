# Advent of Code helpers. Load with `use aoc.nu *`, then:
#
#   aoc new 9            scaffold src/bin/day09.rs and fetch its input
#   aoc new 9 const      scaffold src/bin/day09_const.rs (a second implementation)
#   aoc run day09        run against the real input   (-e: example, -r: release build,
#                        -p 2: only part 2, -w: rerun on every change in src/)
#   aoc bench day09      time each part in-process    (-s: save to the README table)
#   aoc build-time day09_const
#   aoc fetch 9          fetch input + example        (-f: refetch)
#
# A day can be given as `9` or as a binary name; binary names tab-complete.
# With no argument, the most recently edited binary is used.

const ROOT = path self .
const YEAR = 2026
# Sent with every request to adventofcode.com. Eric asks automated clients to
# identify themselves; put a repo URL or contact address here if you like.
const USER_AGENT = "aoc.nu personal input fetcher"

def bin-dir [] { $ROOT | path join src bin }
def bin-file [bin: string] { bin-dir | path join $"($bin).rs" }

def bins [] {
    ls (bin-dir) | where name ends-with ".rs" | get name | path parse | get stem | sort
}

def variants [] { [const fast] }

def pad [day: int] { $day | fill --alignment right --character "0" --width 2 }

def day-of [bin: string] {
    $bin | parse --regex '(?<day>\d+)' | get day.0 | into int
}

# `9` -> day09, nothing -> the most recently edited binary.
def resolve-bin [bin?: string] {
    let bin = if $bin == null {
        let files = ls (bin-dir) | where name ends-with ".rs"
        if ($files | is-empty) { error make --unspanned {msg: "no days yet, run `aoc new`"} }
        $files | sort-by modified | last | get name | path parse | get stem
    } else if $bin =~ '^\d+$' {
        $"day(pad ($bin | into int))"
    } else {
        $bin
    }
    if not (bin-file $bin | path exists) {
        error make --unspanned {msg: $"no such binary: src/bin/($bin).rs"}
    }
    $bin
}

# The puzzle day in AoC's timezone (puzzles unlock at 05:00 UTC).
def today [] {
    let now = (date now) - 5hr | date to-timezone UTC
    if ($now | format date "%Y-%m") != $"($YEAR)-12" {
        error make --unspanned {msg: $"it is not December ($YEAR), pass a day"}
    }
    $now | format date "%d" | into int
}

def check-unlocked [day: int] {
    if $day not-in 1..25 { error make --unspanned {msg: $"no such day: ($day)"} }
    let unlock = $"($YEAR)-12-(pad $day)T05:00:00Z" | into datetime
    if (date now) < $unlock {
        error make --unspanned {msg: $"day ($day) unlocks ($unlock | date humanize)"}
    }
}

def get-page [path: string, --auth] {
    let headers = if $auth {
        let session = ^sops decrypt --extract '["aoc_session"]' ($ROOT | path join secrets.yaml) | str trim
        {User-Agent: $USER_AGENT, Cookie: $"session=($session)"}
    } else {
        {User-Agent: $USER_AGENT}
    }
    http get --raw --headers $headers $"https://adventofcode.com/($YEAR)/day/($path)"
}

# Path to the cached puzzle input, fetching it on first use.
def ensure-input [day: int, --force] {
    let file = $ROOT | path join inputs $"(pad $day).txt"
    if $force or not ($file | path exists) {
        check-unlocked $day
        mkdir ($file | path dirname)
        get-page --auth $"($day)/input" | save --force $file
        print --stderr $"fetched ($file | path relative-to $ROOT)"
    }
    $file
}

# Path to the cached example: the first code block on the puzzle page. That is
# the example on most days; when it is not, edit the file by hand.
def ensure-example [day: int, --force] {
    let file = $ROOT | path join inputs $"(pad $day).example.txt"
    if $force or not ($file | path exists) {
        check-unlocked $day
        let blocks = get-page $"($day)" | parse --regex '(?s)<pre><code>(?<code>.*?)</code></pre>'
        if ($blocks | is-empty) {
            error make --unspanned {msg: $"no code block on the day ($day) page, write ($file) by hand"}
        }
        mkdir ($file | path dirname)
        $blocks.code.0
        | str replace --all --regex '<[^>]+>' ''
        | str replace --all '&lt;' '<'
        | str replace --all '&gt;' '>'
        | str replace --all '&quot;' '"'
        | str replace --all '&#39;' "'"
        | str replace --all '&amp;' '&'
        | save --force $file
        print --stderr $"fetched ($file | path relative-to $ROOT)"
    }
    $file
}

def cargo-run [bin: string, input: string, --release, --bench, --part: int] {
    cd $ROOT
    let profile = if $release { [--release] } else { [] }
    let flags = (if $bench { [--bench] } else { [] }) ++ (if $part != null { [--part $part] } else { [] })
    ^cargo run ...$profile --bin $bin -- ...$flags $input
}

def input-for [bin: string, --example] {
    if $example { ensure-example (day-of $bin) } else { ensure-input (day-of $bin) }
}

def fmt-ns [ns: int] {
    if $ns < 1_000 {
        $"($ns) ns"
    } else if $ns < 1_000_000 {
        $"($ns / 1_000 | math round --precision 1) µs"
    } else if $ns < 1_000_000_000 {
        $"($ns / 1_000_000 | math round --precision 2) ms"
    } else {
        $"($ns / 1_000_000_000 | math round --precision 2) s"
    }
}

# The README block from bench.json: a row per day and a column per variant
# (`day01` is `normal`, `day01_fast` is `fast`), each cell the time of all
# parts together, plus a row of totals. The prose around it lives in README.md.
def bench-report [data: record] {
    let runs = $data | transpose bin run | each {|it|
        let name = $it.bin | parse --regex '^day(?<day>\d+)_?(?<variant>.*)$' | first
        {bin: $it.bin, day: $name.day, variant: $name.variant, time: ($it.run | values | math sum)}
    }
    let variants = $runs | get variant | uniq | sort
    let cell = {|variant, days|
        let times = $runs | where variant == $variant and day in $days | get time
        if ($times | is-empty) { "-" } else { fmt-ns ($times | math sum) }
    }
    let days = $runs | get day | uniq | sort
    let header = ["Day"] ++ ($variants | each {|variant| if $variant == "" { "normal" } else { $variant } })
    # Each day's time links to its source file.
    let rows = $days | each {|day|
        [$day] ++ ($variants | each {|variant|
            let run = $runs | where variant == $variant and day == $day
            if ($run | is-empty) { "-" } else { $"[(fmt-ns $run.0.time)]\(src/bin/($run.0.bin).rs\)" }
        })
    }
    let total = ["**Total**"] ++ ($variants | each {|variant| $"**(do $cell $variant $days)**" })
    [$header (["---"] ++ ($variants | each { "---:" }))] ++ $rows ++ [$total]
        | each {|row| $"| ($row | str join ' | ') |" }
        | str join "\n"
}

# Replaces the block between the bench markers in README.md, adding it if absent.
def write-readme [report: string] {
    let start = "<!-- bench:start -->"
    let end = "<!-- bench:end -->"
    let block = $"($start)\n($report)\n($end)"
    let file = $ROOT | path join README.md
    let readme = if ($file | path exists) { open --raw $file } else { $"# Advent of Code ($YEAR)\n" }
    if ($readme | str contains $start) and ($readme | str contains $end) {
        let before = $readme | split row $start | first
        let after = $readme | split row $end | last
        $"($before)($block)($after)"
    } else {
        $"($readme | str trim --right)\n\n## Benchmarks\n\n($block)\n"
    } | save --force $file
}

# Advent of Code helpers, see the subcommands.
export def main [] {
    scope commands | where name starts-with "aoc " | select name description
}

# Scaffold a new day from templates/day.rs and fetch its input.
export def "aoc new" [
    day?: int # defaults to today's puzzle
    variant?: string@variants # e.g. `const` -> day09_const.rs
] {
    let day = $day | default { today }
    if $day not-in 1..25 { error make --unspanned {msg: $"no such day: ($day)"} }
    let bin = if $variant == null { $"day(pad $day)" } else { $"day(pad $day)_($variant)" }
    let file = bin-file $bin
    if ($file | path exists) { error make --unspanned {msg: $"($bin) already exists"} }
    cp ($ROOT | path join templates day.rs) $file
    print $"created src/bin/($bin).rs"
    try { ensure-input $day | ignore } catch {|err| print --stderr $"input not fetched: ($err.msg)" }
}

# Fetch and cache a day's input and example.
export def "aoc fetch" [
    day?: int # defaults to today's puzzle
    --force (-f) # refetch even if cached
] {
    let day = $day | default { today }
    ensure-input $day --force=$force | ignore
    ensure-example $day --force=$force | ignore
}

# Run a day against its input (debug build unless --release).
export def "aoc run" [
    bin?: string@bins # e.g. `day09_const` or `9`
    --example (-e) # use the example input
    --release (-r) # release build instead of debug
    --part (-p): int # run only this part, e.g. `2`
    --watch (-w) # rerun whenever a file in src/ changes
] {
    let bin = resolve-bin $bin
    let input = input-for $bin --example=$example
    if not $watch { return (cargo-run $bin $input --release=$release --part=$part) }
    # A failed build or a panic must not end the loop.
    let rerun = {|| clear; try { cargo-run $bin $input --release=$release --part=$part } catch { } }
    do $rerun
    for _ in (watch ($ROOT | path join src) --glob=**/*.rs --quiet) { do $rerun }
}

# Time each part of a day in-process.
export def "aoc bench" [
    bin?: string@bins # e.g. `day09` or `9`
    --example (-e) # use the example input
    --save (-s) # record the medians in bench.json and the README table
] {
    let bin = resolve-bin $bin
    let input = input-for $bin --example=$example
    if not $save { return (cargo-run $bin $input --release --bench) }
    if $example { error make --unspanned {msg: "--save records real-input timings, drop --example"} }
    let out = mktemp --tmpdir aoc-bench.XXXXXX
    with-env {AOC_BENCH_OUT: $out} { cargo-run $bin $input --release --bench }
    let medians = open --raw $out | lines | parse "{part} {ns}"
        | reduce --fold {} {|it, acc| $acc | upsert $it.part ($it.ns | into int) }
    rm $out
    let file = $ROOT | path join bench.json
    let data = if ($file | path exists) { open $file } else { {} }
    let data = $data | upsert $bin $medians | sort
    $data | to json | save --force $file
    write-readme (bench-report $data)
    print "saved to bench.json and README.md"
}

# Time a from-scratch release build of one day, with dependencies already built.
export def "aoc build-time" [
    bin?: string@bins # e.g. `day09_const`
] {
    let bin = resolve-bin $bin
    cd $ROOT
    ^cargo build --quiet --release --lib
    touch (bin-file $bin)
    let elapsed = timeit { ^cargo build --quiet --release --bin $bin }
    print $"($bin): built in ($elapsed | format duration sec)"
}
