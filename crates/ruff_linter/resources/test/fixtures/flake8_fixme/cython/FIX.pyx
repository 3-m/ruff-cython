# The FIX rules read comments, so each case is marked from a neighboring line: a trailing
# marker would be part of the comment under test.

# FIXME: Python baseline
# ^ FIX001
# v FIX002
def python_func():  # TODO: baseline
    pass

# Negative case - no comment markers should appear
def python_neg():
    pass

# cdef function with FIXME
# v FIX001
cdef void cdef_fixme():  # FIXME: fix this
    pass

# cdef function with TODO
# v FIX002
cdef void cdef_todo():  # TODO: do this
    pass

# cdef function with XXX
# v FIX003
cdef void cdef_xxx():  # XXX: explain this
    pass

# cdef function with HACK
# v FIX004
cdef void cdef_hack():  # HACK: replace this
    pass

# cdef function with comments in its body
cdef void cdef_body():
    # FIXME: in a cdef body
    # ^ FIX001
    # TODO: in a cdef body
    # ^ FIX002
    pass

# cpdef function with FIXME
# v FIX001
cpdef void cpdef_fixme():  # FIXME: fix this
    pass

# cpdef function with TODO
# v FIX002
cpdef void cpdef_todo():  # TODO: do this
    pass

# cpdef function with XXX
# v FIX003
cpdef void cpdef_xxx():  # XXX: explain this
    pass

# cpdef function with HACK
# v FIX004
cpdef void cpdef_hack():  # HACK: replace this
    pass

# cpdef function with comments in its body
cpdef void cpdef_body():
    # XXX: in a cpdef body
    # ^ FIX003
    # HACK: in a cpdef body
    # ^ FIX004
    pass

# cdef class with methods
# v FIX001
cdef class CythonClass:  # FIXME: class needs work
    cdef int value
    # TODO: in a cdef class body
    # ^ FIX002

    # v FIX002
    def __init__(self):  # TODO: initialize properly
        self.value = 0

    # v FIX003
    cdef void cdef_method(self):  # XXX: optimize method
        pass

    # v FIX004
    cpdef int cpdef_method(self):  # HACK: quick fix
        return self.value
