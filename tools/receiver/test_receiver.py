import sqlite3

from receiver import open_db, store


def test_store_skips_bad_lines_and_resends():
    db = open_db(":memory:")
    body = b"1 open \n2 start level=1 seed=5 moves=20\nnot a line\n3 end level=1 won=1\n"
    assert store(db, "abc", body) == 3
    assert store(db, "abc", body) == 0  # a resend after a lost response adds nothing
    assert db.execute("select fields from events where event='start'").fetchone() == ("level=1 seed=5 moves=20",)


if __name__ == "__main__":
    test_store_skips_bad_lines_and_resends()
    print("ok")
