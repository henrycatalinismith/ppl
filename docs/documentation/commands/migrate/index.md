---
title: ppl migrate Manual Page
layout: command
section: documentation
command: migrate
---

### Name

ppl migrate - Upgrade every contact to vCard 4.0

### Synopsis

    ppl migrate

### Description

Rewrites every contact in the address book as a vCard 4.0 card, and prints the
ID of each contact that changed. In a git address book, all the changes are
saved in a single commit.

ppl reads cards of any version, and upgrades each one when it's next saved.
Running `ppl migrate` once after upgrading to ppl 7 does them all at once
instead, so they don't trickle into your history one at a time.

Cards that are missing the `FN` (full name) field, which vCard 4.0 requires,
are given one made from their `N` field.

vCard 4.0 only allows postal addresses to be typed as `home` or `work`. Any
other address ID is replaced with a seven-character ID made from the address,
and a warning is printed for each one.

Running `ppl migrate` again does nothing.

### Examples

    $ ppl migrate
    alice
    jdoe
    jdoe: address 'holiday' is now 'a1b2c3d' because vCard 4.0 only allows home and work
    $ ppl migrate
