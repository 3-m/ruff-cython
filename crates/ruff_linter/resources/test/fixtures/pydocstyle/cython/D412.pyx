# D412: blank-lines-between-header-and-content (NumPy style)
# gapcheck: --config "lint.pydocstyle.convention='numpy'"

# Python baseline - triggers D412
def python_bad():
    """Toggle the gizmo.

    Short summary
    -------

    A value.
    """  # ^4 D412


# Python baseline - correct format
def python_good():
    """Toggle the gizmo.

    Short summary
    -------
    A value.
    """


# Cython cdef
cdef int cdef_bad():
    """Toggle the gizmo.

    Short summary
    -------

    A value.
    """  # ^4 D412


# Cython cpdef
cpdef int cpdef_bad():
    """Toggle the gizmo.

    Short summary
    -------

    A value.
    """  # ^4 D412


# Cython cdef class
cdef class CythonClass:
    def method_bad(self):
        """Toggle the gizmo.

        Short summary
        -------

        A value.
        """  # ^4 D412
    
    def method_good(self):
        """Toggle the gizmo.

        Short summary
        -------
        A value.
        """


# Negative case
def correct():
    """Toggle the gizmo.

    Short summary
    -------
    A value.
    """
