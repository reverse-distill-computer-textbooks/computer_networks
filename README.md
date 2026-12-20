# Computer Networks

Independent companion to Andrew S. Tanenbaum and David J. Wetherall, *Computer Networks*, fifth edition (Pearson/Prentice Hall, ©2011; first released September 2010; ISBN 9780132126953). Original notes follow the printed chapter and section order, with worked examples and study checks.

- [Chapter index](CHAPTERS.md)
- [Run the Python and Rust example](examples.md)
- [Sources and coverage](REFERENCES.md)

Run `python3 -m http.server 8000` from the checkout and open `http://localhost:8000/` to use the searchable reader. It fetches public rendering libraries; the Markdown files also work on their own. GitHub Pages is not enabled.

## Edition scope

This fifth-edition companion is an explicitly labeled substitute for the 1981 first edition, whose full section structure could not be verified. It does not cover the sixth edition. Historical protocol examples are not deployment recommendations. The security chapter covers defensive practices and security goals only, without attack, exploit, or cryptanalysis instruction.

## Routing lab

If an apparent one-hop shortcut costs ten units while two cheap links cost three in total, shortest path means the two-link route. The offline lab compares Dijkstra's result against a simple-path oracle on small synthetic graphs. It does not contact a network or model real protocol convergence.

![Cheaper route around an expensive direct link](diagrams/routes.svg)
