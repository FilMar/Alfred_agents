# Finding the code the work touches

If `graphify` is installed, find the code the work touches:

```
GRAPHIFY_OUT=.graph graphify update .
GRAPHIFY_OUT=.graph graphify query "<what you are about to write>"
GRAPHIFY_OUT=.graph graphify affected "<symbol you will change>"
```

`query` names the files to read. `affected` lists what depends on the
symbols you will change: that is the blast radius, and it goes into the
spec. `graphify --help` is the authority on the syntax.
