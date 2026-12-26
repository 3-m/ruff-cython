cdef class Counter:
    cdef int hidden
    cdef public int visible


# Python baseline
def python_baseline(obj):
    setattr(obj, "attr", 1)  # B010


# Negative cases
def python_negative(obj, name):
    setattr(obj, name, 1)
    setattr(obj, "not an identifier", 1)
    setattr(obj, "__debug__", 1)
    x = setattr(obj, "attr", 1)


# The rule reports `setattr` on a `Counter` too. It doesn't offer a fix: for the
# C attribute `hidden`, `setattr(counter, "hidden", 1)` raises `AttributeError`,
# but `counter.hidden = 1` on a typed variable writes the C field directly.
def typed_argument(Counter counter):
    setattr(counter, "hidden", 1)  # B010
    setattr(counter, "visible", 1)  # B010


cdef void cdef_function(Counter counter, obj):
    setattr(counter, "hidden", 1)  # B010
    setattr(obj, "attr", 1)  # B010


cpdef void cpdef_function(Counter counter, obj):
    setattr(counter, "hidden", 1)  # B010
    setattr(obj, "attr", 1)  # B010


# Negative cases in C functions
cdef void cdef_negative(obj, name):
    setattr(obj, name, 1)
    setattr(obj, "__debug__", 1)


cdef class Holder:
    cdef object target

    def method(self):
        setattr(self.target, "attr", 1)  # B010
        setattr(self, "target", None)  # B010

    cdef void cdef_method(self, Counter counter):
        setattr(counter, "hidden", 1)  # B010

    cpdef void cpdef_method(self, name):
        setattr(self.target, name, 1)
