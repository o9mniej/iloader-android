package dev.o9mniej.droidloader.usbhost

import android.app.Activity
import android.content.Context
import android.hardware.usb.UsbManager
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONArray
import org.json.JSONObject

@TauriPlugin
class UsbHostPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun listDevices(invoke: Invoke) {
        val manager = activity.getSystemService(Context.USB_SERVICE) as UsbManager
        val devices = JSONArray()

        manager.deviceList.values.forEach { device ->
            val item = JSONObject()
            item.put("deviceName", device.deviceName)
            item.put("vendorId", device.vendorId)
            item.put("productId", device.productId)
            item.put("deviceClass", device.deviceClass)
            item.put("deviceSubclass", device.deviceSubclass)
            item.put("deviceProtocol", device.deviceProtocol)
            item.put("manufacturerName", device.manufacturerName ?: JSONObject.NULL)
            item.put("productName", device.productName ?: JSONObject.NULL)
            devices.put(item)
        }

        val result = JSObject()
        result.put("devices", devices)
        invoke.resolve(result)
    }
}
