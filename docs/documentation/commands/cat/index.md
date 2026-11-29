---
title: ppl cat Manual Page
layout: command
section: documentation
command: cat
---

### Name

ppl cat - List, show or change categories

### Synopsis

    ppl cat (--no-color)
    ppl cat <contact>
    ppl cat <contact> <category>
    ppl cat <contact> (-d | --delete) <category>

### Description

With no arguments, the categories of each contact in the address book are
listed.

If a `<contact>` is specified, their categories are shown. If both a
`<contact>` and a `<category>` are given, then the category is added to the
contact, unless they're already in it. If the `--delete` or `-d` flag is set,
then the given `<category>` is removed from the specified `<contact>`.

Categories are stored in the vCard `CATEGORIES` property. Use
`ppl ls cat:<category>` to list every contact in a category.

If the `--no-color` flag is set, then the list of categories will be printed
without any ANSI color escape codes, regardless of any configuration settings.

### Examples

    $ ppl cat jdoe friends
    $ ppl cat jdoe climbing
    $ ppl cat fred work
    $ ppl cat jdoe
    friends
    climbing
    $ ppl cat
    fred:  work
    jdoe:  friends, climbing
    $ ppl ls cat:friends
    jdoe: John Doe <jdoe@example.org>
