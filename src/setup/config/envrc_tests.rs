use super::*;

/// The variables of `text`, with `HOME=/h` and `PATH=/bin` in the environment of zendo, and the
/// number of the line where zendo stopped.
fn read(text: &str) -> (Vec<(String, String)>, Option<usize>) {
    let env = |k: &str| match k {
        "HOME" => Some("/h".to_string()),
        "PATH" => Some("/bin".to_string()),
        "HOSTNAME" => Some("of-zendo".to_string()),
        _ => None,
    };
    let (vars, stopped) = read_envrc(text, &env, Path::new("/h"));
    (vars.into_iter().collect(), stopped)
}

fn pairs(want: &[(&str, &str)]) -> Vec<(String, String)> {
    want.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

/// The names of the variables that zendo takes from `text`.
fn names(text: &str) -> Vec<String> {
    read(text).0.into_iter().map(|(k, _)| k).collect()
}

// ENV-4: the forms of a variable line: with `export` and without, a tab after `export`, a comment
// after the value, an empty value.
#[test]
fn the_forms_of_a_variable_line() {
    let (vars, stopped) = read("export A=1\nB=2 # two\n\n# a comment\nexport\tC=\"three\"\t# 3\nexportG=1\nD=4#5\nE=\nF='x y'\n");
    assert_eq!(vars, pairs(&[("A", "1"), ("B", "2"), ("C", "three"), ("D", "4#5"), ("E", ""), ("F", "x y"), ("exportG", "1")]));
    assert_eq!(stopped, None);
}

// ENV-9: zendo stops at the first line that is no variable line, and takes no line after it: a
// shell that runs the file can give another value to every variable there, or end before it.
#[test]
fn zendo_stops_at_the_first_other_line() {
    let (vars, stopped) = read("A=1\nif [ -n \"$CI\" ]; then\n  export A=ci\nfi\nB=2\n");
    assert_eq!((vars, stopped), (pairs(&[("A", "1")]), Some(2)));
    for other in [
        "touch marker", "source ./other.sh", ". ./other.sh", "eval \"B=2\"", "unset A", "exit 0", "return 0", "cd /", "set -e", "use flake", "PATH_add bin", "source_up", "dotenv",
        "read -r B < f", "f() { echo hi; }", "{ echo a; }", "(", "cat <<END", "[ -f x ] && B=2", "true; B=2", "export", "export B", "1E=2",
    ] {
        let text = format!("A=1\n{other}\nB=2\nC=3\n");
        assert_eq!(read(&text), (pairs(&[("A", "1")]), Some(2)), "{other}");
    }
}

// ENV-9: a line that sets a variable in a way that zendo does not read is such a line too: a value
// that the shell must find, a value for one command, two variables in a line, a line that goes on,
// a text over several lines, a list, a declaration, a redirection.
#[test]
fn a_variable_that_zendo_cannot_read_stops_it() {
    for other in [
        "B=$(id)", "B=`id`", "B=\"a`id`\"", "B=\"$(id)\"", "B=1; id", "B=a b", "B=1 C=2", "B=1 npm run build", "B=2 \\", "B=a\\ b", "B='a'\"b\"", "B=\"first", "B='first", "B=(", "B=(a b)", "B+=x",
        "declare -x B=1", "readonly B=1", "local B=1", "typeset B=1", "export B=1 || exit 1", "B=1 >/dev/null", "B=${HOME:-x}", "B=$1", "B=$?", "B=${HOME", "B=~other/x", "B='3'#x",
        "B=a{b,c}d", "B={1..3}", "B=$'a'", "export -n B=1", ": \"${B:=x}\"",
    ] {
        let text = format!("A=1\n{other}\nC=3\n");
        assert_eq!(read(&text), (pairs(&[("A", "1")]), Some(2)), "{other}");
    }
}

// ENV-8: zendo puts the value of `$NAME` and `${NAME}` and the home folder for `~` itself: a
// variable of the file that stands above, else of the environment of zendo, else empty.
#[test]
fn values_expand_variables_and_the_home_folder() {
    let text = "export PATH=\"$HOME/bin:$PATH\"\nB=${HOME}x\nC=$PATH:~/c\nT=~/t\nU=~\nN=\"<$NOT_SET>\"\nQ='$HOME ~'\nE=\"a\\\"b\\$HOME ~ {x,y}\"\nW=x~y\nF=ok$\n";
    let (vars, stopped) = read(text);
    let want = [("B", "/hx"), ("C", "/h/bin:/bin:/h/c"), ("E", "a\"b$HOME ~ {x,y}"), ("F", "ok$"), ("N", "<>"), ("PATH", "/h/bin:/bin"), ("Q", "$HOME ~"), ("T", "/h/t"), ("U", "/h"), ("W", "x~y")];
    assert_eq!(vars, pairs(&want));
    assert_eq!(stopped, None);
    // A new value of a variable counts for the lines below, also for `~` after a new `HOME`.
    assert_eq!(read("A=1\nB=$A\nA=2\nC=$A\nHOME=/other\nD=~/x\nE=\"$HOME/y\"\n").0, pairs(&[("A", "2"), ("B", "1"), ("C", "2"), ("D", "/other/x"), ("E", "/other/y"), ("HOME", "/other")]));
}

// ENV-8: the shell sets some variables itself, so their values in the environment of zendo are
// not the values in a shell: a line that uses one needs the shell.
#[test]
fn a_variable_of_the_shell_needs_the_shell() {
    for name in ["UID", "EUID", "HOSTNAME", "OSTYPE", "RANDOM", "SHLVL", "OLDPWD", "BASH_VERSION", "HOSTTYPE", "MACHTYPE", "PPID", "SECONDS", "IFS"] {
        assert_eq!(read(&format!("A=1\nB=${name}\nC=3\n")), (pairs(&[("A", "1")]), Some(2)), "{name}");
        assert_eq!(names(&format!("B=\"x${{{name}}}\"\n")), [""; 0], "{name}");
    }
}

// ENV-7: the message names the file and the line where zendo stopped.
#[test]
fn the_message_names_the_line_where_zendo_stopped() {
    assert_eq!(stopped_problem(Path::new("/r/.envrc"), None), None);
    let said = stopped_problem(Path::new("/r/.envrc"), Some(5)).unwrap();
    assert!(said.contains("/r/.envrc") && said.contains("stopped at line 5"), "{said}");
}
