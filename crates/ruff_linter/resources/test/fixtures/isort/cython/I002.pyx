# gapcheck: --config "lint.isort.required-imports=['from __future__ import annotations']"
# ^ I002
# not-applicable(cdef, cpdef, cdef class): rule scope "/// Adds any required imports, as specified by the user, to the top of the"

# Positive case: file-level violation, no import present
x = 1

# Python function
def py_f():
    y = 1

# cdef function
cdef void cdef_f():
    z = 1

# cpdef function
cpdef void cpdef_f():
    a = 1

# cdef class
cdef class C:
    def py_method(self):
        b = 1
    
    cdef void cdef_method(self):
        c = 1
    
    cpdef void cpdef_method(self):
        d = 1
