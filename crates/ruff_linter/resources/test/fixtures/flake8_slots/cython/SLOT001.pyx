# not-applicable(cdef): rule scope "Checks for subclasses of `tuple` that lack a `__slots__` definition."
# not-applicable(cpdef): rule scope "Checks for subclasses of `tuple` that lack a `__slots__` definition."
# not-applicable(cdef class): cython error "inheritance from PyVarObject types like 'tuple' is not currently supported"

# Python baseline: regular class inheriting from tuple without __slots__
class Bad(tuple):  # SLOT001
    pass

# OK: has slots
class Good(tuple):
    __slots__ = ("foo",)

# Negative: not a tuple subclass
class NotTuple:
    pass
