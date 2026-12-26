# not-applicable(cdef): wildcard imports make builtin lookup uncertain
# not-applicable(cpdef): wildcard imports make builtin lookup uncertain
# not-applicable(cdef class): wildcard imports make builtin lookup uncertain

from libcpp.complex cimport *

complex  # F405
