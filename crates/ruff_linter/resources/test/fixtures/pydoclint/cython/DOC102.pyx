# DOC102: docstring-extraneous-parameter
# gapcheck: --config 'lint.pydocstyle.convention="google"'

def python_function(a):
    """Return the argument.

    Args:
        a (int): The value.
        b (int): Not a parameter of this function.

    Returns:
        int: The value.
    """  # ^4 DOC102
    return a


cdef object _cdef_func(int a):
    """Return the argument.

    Args:
        a (int): The value.
        b (int): Not a parameter.

    Returns:
        object: The value.
    """  # ^4 DOC102
    return a


cpdef object _cpdef_func(int a):
    """Return the argument.

    Args:
        a (int): The value.
        b (int): Not a parameter.

    Returns:
        object: The value.
    """  # ^4 DOC102
    return a


cdef class CythonClass:
    def method(self, a):
        """Return the argument.

        Args:
            a (int): The value.
            b (int): Not a parameter of this method.

        Returns:
            int: The value.
        """  # ^4 DOC102
        return a
