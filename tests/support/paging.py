"""Check continuation progress against fixture row counts and served byte ranges."""


class Pages:
    def __init__(self, maximum):
        self.maximum = maximum
        self.count = 0
        self.cursors = set()

    def accept(self, items, cursor):
        self.count += len(items)
        assert self.count <= self.maximum, (self.count, self.maximum)
        if cursor is not None:
            assert cursor not in self.cursors and len(self.cursors) < self.maximum, cursor
            self.cursors.add(cursor)


class Chunks:
    def __init__(self, field=None):
        self.cursors = set()
        self.end = field["offset"] if field else None
        self.total = field["total"] if field else None

    def accept(self, cursor, part):
        assert cursor not in self.cursors, cursor
        self.cursors.add(cursor)
        if self.end is None:
            self.end = part["offset"]
            self.total = part["total"]
        if "offset" in part:
            assert part["offset"] == self.end and part["total"] == self.total, part
        assert part["text"], part
        self.end += len(part["text"].encode())
        assert self.end <= self.total and (part["next_cursor"] is None) == (self.end == self.total), part
