# Q002: bad-quotes-docstring
# By default, flake8-quotes prefers double quotes for docstrings

# Python baseline - good double quote docstrings
"""Module docstring with double quotes"""

def func():
    """Function docstring with double quotes"""
    pass

class Cls:
    """Class docstring with double quotes"""
    pass

# Python baseline - bad single quote docstring
def bad_func():
    'Single quote function docstring'  # Q002
    pass

# Cython: cdef function with good double quote docstring
cdef void c_func():
    """Cdef function docstring with double quotes"""
    pass

# Cython: cdef function with bad single quote docstring
cdef void bad_c_func():
    'Single quote cdef docstring'  # Q002
    pass

# Cython: cpdef function with bad single quote docstring
cpdef void bad_cp_func():
    'Single quote cpdef docstring'  # Q002
    pass

# Cython: cdef class
cdef class CythonClass:
    """Cdef class docstring with double quotes"""
    
    def method(self):
        """Method docstring with double quotes"""
        pass
    
    def bad_method(self):
        'Method docstring with single quote'  # Q002
        pass
    
    cdef void c_method(self):
        """Cdef method docstring with double quotes"""
        pass
    
    cdef void bad_c_method(self):
        'Cdef method with single quote'  # Q002
        pass
