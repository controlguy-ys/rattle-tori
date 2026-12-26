"""Small helpers for scripted source edits: every replaced text has to be there."""
def sub(p, pairs):
    t = open(p, encoding='utf-8').read()
    for a, b in pairs:
        assert t.count(a) >= 1, (p, t.count(a), a[:110])
        t = t.replace(a, b, 1)
    open(p, 'w', encoding='utf-8').write(t)
