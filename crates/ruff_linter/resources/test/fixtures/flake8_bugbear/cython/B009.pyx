# getattr-with-constant

class Obj:
    attr = 1

# Python: should report
def py_fn():
    x = Obj()
    getattr(x, 'attr')  # B009

# Python: should NOT report
def py_fn_ok():
    x = Obj()
    y = 'attr'
    getattr(x, y)  # OK - not a constant
    getattr(x, '__123')  # OK - dunder
    getattr(x, '123abc')  # OK - numeric prefix


# cdef function: should report
cdef void c_fn():
    x = Obj()
    getattr(x, 'attr')  # B009


# cpdef function: should report
cpdef void cp_fn():
    x = Obj()
    getattr(x, 'attr')  # B009


# cdef function: should NOT report
cdef void c_fn_ok():
    x = Obj()
    getattr(x, '__private')  # OK - dunder


# cdef class: should report
cdef class MyClass:
    def method(self):
        z = Obj()
        getattr(z, 'attr')  # B009

    def method_ok(self):
        z = Obj()
        z.attr  # OK - direct access


# The rule reports `getattr` on a `Counter` too. It doesn't offer a fix: for the
# C attribute `hidden`, `getattr(counter, "hidden")` raises `AttributeError`,
# but `counter.hidden` on a typed variable reads the C field directly.
cdef class Counter:
    cdef int hidden
    cdef public int visible


def typed_argument(Counter counter):
    getattr(counter, "hidden")  # B009
    getattr(counter, "visible")  # B009


cdef void cdef_typed(Counter counter):
    getattr(counter, "hidden")  # B009


cpdef void cpdef_typed(Counter counter):
    getattr(counter, "hidden")  # B009
