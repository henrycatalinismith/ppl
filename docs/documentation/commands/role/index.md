---
title: ppl role Manual Page
layout: command
section: documentation
command: role
---

### Name

ppl role - List, show or change roles

### Synopsis

    ppl role
    ppl role <contact>
    ppl role <contact> <role>
    ppl role <contact> (-d | --delete) <role>

### Description

With no arguments, the roles of each contact in the address book are listed.

If a `<contact>` is specified, the roles of that contact are shown.

If both a `<contact>` and a `<role>` are given, then the role is added to that
contact's roles.

If the `--delete` or `-d` flag is set, then the given `<role>` is deleted from
the specified `<contact>`.

Roles are stored in the vCard `ROLE` property, which describes the function a
contact plays in their organization, as opposed to their job title.

### Examples

    $ ppl role jdoe "Project Leader"
    $ ppl role adam "Executive"
    $ ppl role jdoe
    Project Leader
    $ ppl role
    adam:  Executive
    jdoe:  Project Leader

### See Also

* [ppl org]({{ "/documentation/commands/org" | relative_url }})
* [ppl title]({{ "/documentation/commands/title" | relative_url }})
* [color output]({{ "/documentation/configuration/color_role" | relative_url }})
