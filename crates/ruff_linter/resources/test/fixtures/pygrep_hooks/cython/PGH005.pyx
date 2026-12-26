import asyncio
from unittest import mock

# Python baseline
def python_baseline(my_mock):
    assert my_mock.not_called()  # PGH005
    assert my_mock.called_once_with  # PGH005
    my_mock.assert_called  # PGH005
    my_mock.assert_called_once_with  # PGH005


# Negative cases: the assertion methods are called
def python_negative(my_mock):
    assert my_mock.call_count == 1
    assert my_mock.called
    my_mock.assert_not_called()
    my_mock.assert_called_once_with(1)
    """like :meth:`Mock.assert_called_once_with`"""


# Cython: typed locals and parameters
def typed_local(object my_mock, int count):
    cdef int expected = 1
    assert my_mock.called_with  # PGH005
    my_mock.assert_not_called  # PGH005
    assert my_mock.call_count == expected


# The async mock assertions
async def async_mock(my_mock):
    assert my_mock.awaited_once_with()  # PGH005
    my_mock.assert_awaited  # PGH005
    my_mock.assert_awaited_once()


cdef void cdef_function(my_mock):
    assert my_mock.not_called()  # PGH005
    my_mock.assert_called_once_with  # PGH005
    my_mock.assert_called_once_with(1)


cpdef void cpdef_function(my_mock):
    assert my_mock.not_called  # PGH005
    my_mock.assert_not_called  # PGH005
    my_mock.assert_not_called()


cdef class Checker:
    cdef object mock

    def method(self):
        assert self.mock.called_once_with()  # PGH005
        self.mock.assert_has_calls  # PGH005
        assert self.mock.called

    cdef void cdef_method(self):
        assert self.mock.has_calls()  # PGH005
        self.mock.assert_any_call  # PGH005

    cpdef void cpdef_method(self):
        assert self.mock.called_once  # PGH005
        self.mock.assert_called  # PGH005
        self.mock.assert_called()
