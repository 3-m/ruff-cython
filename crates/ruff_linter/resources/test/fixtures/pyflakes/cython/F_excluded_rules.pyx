# `return-outside-function` (F706) and `yield-outside-function` (F704) run on
# Cython, so the valid function bodies below must remain clean when every pyflakes
# rule is selected.
cdef int add(int a, int b):
    return a + b


cdef class Counter:
    cdef int value

    cdef int next(self):
        return self.value


cpdef int cpdef_add(int a, int b):
    # F621 check never fires due to incomplete implementation
    return a + b

