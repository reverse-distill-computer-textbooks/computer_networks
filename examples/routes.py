"""Distance calculation on small synthetic directed graphs."""
from heapq import heappop, heappush


def distances(g, src):
    best = [None] * len(g)
    best[src] = 0
    queue = [(0, src)]
    while queue:
        d, u = heappop(queue)
        if best[u] != d:
            continue
        for v, w in g[u]:
            alt = d + w
            if best[v] is None or alt < best[v]:
                best[v] = alt
                heappush(queue, (alt, v))
    return best


def oracle(g, src):
    best = [None] * len(g)

    def visit(u, seen, d):
        if best[u] is None or d < best[u]:
            best[u] = d
        for v, w in g[u]:
            if v not in seen:
                visit(v, seen | {v}, d + w)

    visit(src, {src}, 0)
    return best


if __name__ == "__main__":
    cases = 0
    for bits in range(4**6):
        g = [[], [], []]
        code = bits
        for u in range(3):
            for v in range(3):
                if u != v:
                    w, code = code % 4, code // 4
                    if w:
                        g[u].append((v, w - 1))
        for src in range(3):
            assert distances(g, src) == oracle(g, src)
            cases += 1
    example = distances([[(1, 5), (2, 1)], [], [(1, 2)], []], 0)
    assert example == [0, 3, 1, None]
    print(f"graph_source_cases={cases} example=0,3,1,unreachable")
