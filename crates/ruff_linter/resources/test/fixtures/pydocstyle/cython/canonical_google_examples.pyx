# D417: undocumented-param
# gapcheck: --config "lint.pydocstyle.convention='google'"
# Python case - undocumented parameter y
def python_func(x, y):  # D417
    """Toggle the gizmo.

    Args:
        x: First param

    """


# Cython cdef case
cdef int cdef_func(int x, int y):  # D417
    """Toggle the gizmo.

    Args:
        x: First param

    """


# Cython cpdef case
cpdef int cpdef_func(int x, int y):  # D417
    """Toggle the gizmo.

    Args:
        x: First param

    """


# Cython cdef class with method
cdef class CythonClass:
    def method(self, x, y):  # D417
        """Toggle the gizmo.

        Args:
            x: First param

        """

