# Test ISC004: implicit-string-concatenation-in-collection-literal
# In list
x = [
    "foo"  # ISC004
    "bar"
]

# In dict
d = {
    "key": "value1"
    "value2"
}

# In tuple (implied by parens)
t = (
    "first"
    "second"
)

# In cdef function
cdef void check_list():
    items = [
        "first"  # ISC004
        "second"
    ]

# In cpdef function
cpdef list check_list_cpdef():
    items = [
        "first"  # ISC004
        "second"
    ]
    return items

# In cdef class method
cdef class ListChecker:
    def get_items(self):
        return [
            "a"  # ISC004
            "b"
        ]
