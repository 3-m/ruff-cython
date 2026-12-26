# django-raw-sql in various contexts

from django.db.models.expressions import RawSQL

# Python baseline
def py_fn():
    query = "SELECT * FROM users"
    RawSQL(query, [])  # S611

# cdef function
cdef void c_fn():
    query = "SELECT * FROM users"
    RawSQL(query, [])  # S611

# cpdef function
cpdef void cp_fn():
    query = "SELECT * FROM users"
    RawSQL(query, [])  # S611

# cdef class with method
cdef class MyClass:
    def method(self):
        query = "SELECT * FROM users"
        RawSQL(query, [])  # S611

# Negative
def ok_fn():
    RawSQL("SELECT 1", [])
