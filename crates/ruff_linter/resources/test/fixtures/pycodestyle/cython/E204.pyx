# E204: whitespace-after-decorator
# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cdef class): cython error "Cdef functions/classes cannot take arbitrary decorators."

def deco(f):
    return f

@ deco  # E204
def f():
    pass

@deco
def g():
    pass
