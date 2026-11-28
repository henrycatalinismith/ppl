---
title: ppl bdays Manual Page
layout: command
section: documentation
command: bdays
---

### Name

ppl bdays - List upcoming birthdays

### Synopsis

    ppl bdays [<days>]

### Description

Lists every contact whose next birthday falls within the next `<days>` days,
soonest first, along with the date, how far away it is and the age they'll be.
`<days>` defaults to 30. Contacts born on 29 February celebrate on 28 February
in common years.

Exits with a non-zero status when nobody has a birthday coming up, so it can be
used in scripts.

### Examples

    $ ppl bdays
    fred:  2026-11-28  today        41
    jdoe:  2026-12-02  in 4 days    33
    $ ppl bdays 1 && echo "Buy a card"

### See Also

* [ppl bday](../bday)
* [ppl age](../age)
