{
  "name": "{{title}}",
  "id": "{{title_id}}",
  "version": "{{version}}",
  "process": "eboot.bin",
  "mods": [
    {
      "name": "Infinite Ammo",
      "type": "checkbox",
      "memory": [
        {
          "offset": "1F2A3B4",
          "on": "90909090",
          "off": "418987A000000000"
        }
      ]
    }
  ],
  "credits": [
    "{{author}}"
  ]
}
