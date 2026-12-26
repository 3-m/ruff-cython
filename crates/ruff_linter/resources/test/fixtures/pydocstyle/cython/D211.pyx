# D211: blank-line-before-class
# not-applicable(cdef, cpdef): rule scope "Checks for docstrings on class definitions that are preceded by a blank"

class PythonClass:

    """Docstring with blank line."""  # D211


cdef class CythonClass:

    """Docstring with blank line."""  # D211
