---
title: ppl title Manual Page
layout: command
section: documentation
command: title
---

### Name

ppl title - List, show or change job titles

### Synopsis

    ppl title
    ppl title <contact>
    ppl title <contact> <title>
    ppl title <contact> (-d | --delete) <title>

### Description

With no arguments, the job titles of each contact in the address book are
listed.

If a `<contact>` is specified, the job titles of that contact are shown.

If both a `<contact>` and a `<title>` are given, then the title is added to
that contact's job titles.

If the `--delete` or `-d` flag is set, then the given `<title>` is deleted
from the specified `<contact>`.

Job titles are stored in the vCard `TITLE` property.

### Examples

    $ ppl title jdoe "Software Engineer"
    $ ppl title adam "Chief Executive Officer"
    $ ppl title jdoe
    Software Engineer
    $ ppl title
    adam:  Chief Executive Officer
    jdoe:  Software Engineer

### See Also

* [ppl org]({{ "/documentation/commands/org" | relative_url }})
* [ppl role]({{ "/documentation/commands/role" | relative_url }})
* [color output]({{ "/documentation/configuration/color_title" | relative_url }})
