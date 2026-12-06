// SRVPRO_PLUGIN_NAME srvpro::plugin::base::field
import { useState } from 'preact/hooks'
import { BugOutlined } from '@ant-design/icons'
import { App as AntdApp, Button, Modal, Tooltip } from 'antd'

export function Field({ room }: { room: string }) {
  const [text, set_text] = useState<string | null>(null)
  const { message } = AntdApp.useApp()

  const show = async () => {
    try {
      const response = await srvpro_fetch(`/api/field/${encodeURIComponent(room)}`)
      if (!response.ok) throw new Error(`无法获取房间 field：${response.status}`)
      set_text(JSON.stringify(await response.json(), null, 2))
    } catch (failure) {
      message.error(failure instanceof Error ? failure.message : '无法获取房间 field')
    }
  }

  return (
    <>
      <Tooltip title="输出 field"><Button type="text" icon={<BugOutlined />} onClick={show} /></Tooltip>
      {text !== null && (
        <Modal open title={`field：${room}`} width={720} footer={null} onCancel={() => set_text(null)}>
          <pre style={{ margin: 0, maxHeight: '60vh', overflow: 'auto' }}>{text}</pre>
        </Modal>
      )}
    </>
  )
}
