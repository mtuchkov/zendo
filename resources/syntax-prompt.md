zendo shows no syntax colors for the files of this repository with these extensions: {{EXTENSIONS}}.
Give zendo a syntax for each of them.

A syntax is a `.sublime-syntax` file in the folder {{PLUGINS}}. zendo loads each file of that folder
while it runs. Its colors come from the first part of the scope of each token: `comment`, `string`,
`constant`, `keyword`, `storage`, `entity.name`, `support.type` and `support.function`. Other scopes
show no color.

Do these steps for each extension:

1. Find a ready syntax of the language: a `.sublime-syntax` file of a Sublime Text package, of the
   assets of `bat`, or of another public repository. Use only the `.sublime-syntax` format. A
   `.tmLanguage` file does not load.
2. Install the syntax with each syntax that it refers to. A syntax can use another one with
   `scope:<name>`, `embed:` or a file name; the package often has it as a second file. Without it, the
   colors stop in the middle of a file.
3. Check each file with `zendo doctor`. Its line `highlight` names each language that loads, and each
   syntax that refers to a syntax that zendo does not have. Remove a file that does not load, and try
   another syntax.
4. If you find no syntax that loads, read the files of the repository with that extension. Find the
   structure of the language: its comments, strings, numbers, keywords, names and brackets, its first
   lines, the tools of the repository that read these files, and the language that it looks like.
   Then write the syntax yourself, and put in its first lines a comment that names the language that
   it is based on.
5. Ask the user only when you cannot name the language, or when you have more than one candidate.
   Name your guesses in the question, for example: "`.foo` looks like Lisp or like Clojure. Which is
   it?" Do not ask "what language is this?" without guesses.
6. If the user gives no answer about a language, add its extension to `declined` in the section
   `[highlight]` of {{CONFIG}}, for example `declined = ["foo"]`, and keep the other lines of the
   file. zendo then does not ask about it again.
7. Check each syntax on the real files of the repository, not on an example: hold its patterns
   against the lines of some of these files, and make sure that keywords, strings and comments get
   the scopes above and that each context that a line opens closes again.

At the end, list each extension with what you did: the syntax that you installed and its source, the
syntax that you wrote, or the extension that you declined.
