# Common passwords

`common-passwords.txt` contains the passwords that Ferrix refuses because many people use them: those with 15 to 128 characters among the 1,000,000 most common ones, in lower case and in Unicode NFC, sorted. Shorter ones are refused because of their length.

- **Data:** "10 million passwords" by Mark Burnett, who [released it to the public domain](https://web.archive.org/web/20150211131735/https://xato.net/passwords/ten-million-passwords/) in 2015
- **Copy:** `Passwords/Common-Credentials/xato-net-10-million-passwords-1000000.txt` of [SecLists](https://github.com/danielmiessler/SecLists) at commit `c205c36a445bff37f8e58a9ec829105cd4975c58`, under the MIT license, Copyright (c) 2018 Daniel Miessler

This creates the file again from that copy:

```sh
python3 -c '
import sys, unicodedata
lines = sys.stdin.read().replace("\r", "").split("\n")
passwords = {unicodedata.normalize("NFC", line).lower() for line in lines}
sys.stdout.writelines(p + "\n" for p in sorted(passwords) if 15 <= len(p) <= 128)
' < xato-net-10-million-passwords-1000000.txt > common-passwords.txt
```

The binary contains the list, so a release has to include this license.

## License of SecLists

Copyright (c) 2018 Daniel Miessler

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
