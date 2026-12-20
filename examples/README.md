# Routing lab: least-cost paths

For Chapter 5, model a small directed topology as a graph with nonnegative link costs. Dijkstra finalizes the smallest tentative distance first; the priority queue may still hold an older estimate, so discard it when it disagrees with the current best. A separate oracle enumerates paths without repeated vertices. This suffices for distance because deleting a cycle cannot increase the cost when every edge is nonnegative.

In the example, node 0 can reach node 1 directly for 5 units or via node 2 for 3; node 3 is unreachable. Every directed three-vertex topology is generated with each non-self edge absent or weighted 0, 1, or 2. The programs compare all three distances for each of 12,288 graph/source cases. This includes disconnected graphs, ties, and zero-cost cycles. The lab does not choose between equal-cost routes or model protocol messages, convergence, negative costs or very large graphs.

Run from the repository root:

```sh
python3 examples/routes.py > /tmp/net-python.out
rustc --edition=2021 -D warnings examples/routes.rs -o /tmp/net-routes
/tmp/net-routes > /tmp/net-rust.out
diff -u /tmp/net-python.out /tmp/net-rust.out
cat /tmp/net-rust.out
```

Expected: `graph_source_cases=12288 example=0,3,1,unreachable`.
