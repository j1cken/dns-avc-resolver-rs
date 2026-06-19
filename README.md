# dns-avc-resolver-rs

Mimics ```dig +short -t AVC example.com``` as an HTTP REST API call.

## Test 

```
$ curl -vvv http://127.0.0.1:3000/resolve/mx1.vs-nfd.net                 (main*)
*   Trying 127.0.0.1:3000...
* Connected to 127.0.0.1 (127.0.0.1) port 3000
> GET /resolve/mx1.vs-nfd.net HTTP/1.1
> Host: 127.0.0.1:3000
> User-Agent: curl/8.7.1
> Accept: */*
>
* Request completely sent off
< HTTP/1.1 200 OK
< content-type: application/json
< content-length: 207
< date: Fri, 19 Jun 2026 15:05:54 GMT
<
* Connection #0 to host 127.0.0.1 left intact
{"domain":"mx1.vs-nfd.net","records":["source:DNS-AS,app-name:SMTP,app-fqdn:mx1.vs-nfd.net,app-id:L3:25,app-class:BD,ipv4:[193.34.29.201/32],ipv6:[2001:67c:21b0:4029:193:34:29:201/128],port-range:[TCP/25]"]}
$
```
## Container Image

Find a container image at [quay.io](https://quay.io/repository/j1cken/dns-avc-resolver-rs).
