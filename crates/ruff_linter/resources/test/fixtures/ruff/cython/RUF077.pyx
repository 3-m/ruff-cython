# not-applicable(cdef): rule scope "Checks for default values on receiver parameters (e.g., `self`, `cls`) in method definitions."
# not-applicable(cpdef): rule scope "Checks for default values on receiver parameters (e.g., `self`, `cls`) in method definitions."
# not-applicable(cdef class): cython error "This argument cannot have a default value"

# Python baseline - method with self default
class PythonClass:
    def method(self=None):  # RUF077
        pass

# Correct Python
class CorrectPython:
    def method(self):
        pass
