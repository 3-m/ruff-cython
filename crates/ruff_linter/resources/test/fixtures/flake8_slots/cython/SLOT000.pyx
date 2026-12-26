# not-applicable(cdef): rule scope "Checks for subclasses of `str` that lack a `__slots__` definition."
# not-applicable(cpdef): rule scope "Checks for subclasses of `str` that lack a `__slots__` definition."

# Python baseline: regular class inheriting from str without __slots__
class Bad(str):  # SLOT000
    pass

# OK: has slots
class Good(str):
    __slots__ = ["foo"]

# not-applicable(cdef class): extension types have no `__dict__`, so a `str` subclass needs no `__slots__`
cdef class CdefStr(str):
    pass

# Negative: not a str subclass
class NotStr:
    pass
