cdef int c_function():
    '''cdef docstring'''  # Q002
    '''not a docstring'''
    return 1


cpdef int cp_function():
    'cpdef docstring'  # Q002
    'not a docstring'
    return 2


cdef class Point:
    '''cdef class docstring'''  # Q002
    '''not a docstring'''

    cdef int c_method(self):
        '''cdef method docstring'''  # Q002
        return 1

    cpdef int cp_method(self):
        'cpdef method docstring'  # Q002
        return 2


class PythonClass:
    '''class docstring'''  # Q002
