# not-applicable(cdef): wildcard imports make builtin lookup uncertain
# not-applicable(cpdef): wildcard imports make builtin lookup uncertain
# not-applicable(cdef class): wildcard imports make builtin lookup uncertain

# This module does not declare `complex`, so the Python builtin remains usable.
from libc.math cimport *

complex
