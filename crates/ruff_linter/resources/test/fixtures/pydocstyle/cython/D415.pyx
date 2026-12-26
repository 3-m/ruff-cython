# D415: missing-terminal-punctuation
# Python case
def python_func():
    """Toggle the gizmo"""  # D415


# Cython cdef case
cdef int cdef_func():
    """Toggle the gizmo"""  # D415


# Cython cpdef case
cpdef int cpdef_func():
    """Toggle the gizmo"""  # D415


# Cython cdef class with method
cdef class CythonClass:
    def method(self):
        """Toggle the gizmo"""  # D415
