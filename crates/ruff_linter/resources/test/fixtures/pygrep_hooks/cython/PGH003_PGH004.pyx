# The rules read comments, so each case is marked from the line below it: a trailing marker
# would be part of the comment under test.
from foo import bar  # type: ignore
# ^ PGH003
value = 1  # noqa
# ^ PGH004


cdef int cdef_func():
    cdef int a = bar  # type: ignore
    # ^ PGH003
    cdef int b = 1  # noqa
    # ^ PGH004
    return a + b


cpdef int cpdef_func():
    x = bar  # type: ignore
    # ^ PGH003
    y = 1  # noqa
    # ^ PGH004
    return x + y


cdef class Holder:
    cdef int field  # type: ignore
    # ^ PGH003

    cdef int method(self):
        return 1  # noqa
        # ^ PGH004


# Negative cases: a specific code is not blanket.
ok_type = bar  # type: ignore[attr-defined]
ok_noqa = 1  # noqa: F401
