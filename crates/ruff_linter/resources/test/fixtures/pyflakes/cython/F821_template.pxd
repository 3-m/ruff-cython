# not-applicable(cdef): wrapper syntax is a declaration block, not a function body.
# not-applicable(cpdef): wrapper syntax is a declaration block, not a function body.
# not-applicable(cdef class): wrapper syntax is not accepted in an extension class body.
# Wrapper names do not define template parameters.
with template[T]:
    T value(T argument)  # F821

# The declaration belongs to the enclosing scope.
with template[Ignored]:
    int declared

cdef int sizes[sizeof(declared)]
