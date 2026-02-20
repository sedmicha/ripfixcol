use crate::ipfix;

pub struct Message<'a> {
    pub data: &'a [u8],
}

impl Message<'_> {
    pub fn version(&self) -> u16 {
        u16::from_be_bytes([self.data[0], self.data[1]])
    }

    pub fn length(&self) -> u16 {
        u16::from_be_bytes([self.data[2], self.data[3]])
    }

    pub fn export_time(&self) -> u32 {
        u32::from_be_bytes([self.data[4], self.data[5], self.data[6], self.data[7]])
    }

    pub fn seq_num(&self) -> u32 {
        u32::from_be_bytes([self.data[8], self.data[9], self.data[10], self.data[11]])
    }

    pub fn odid(&self) -> u32 {
        u32::from_be_bytes([self.data[12], self.data[13], self.data[14], self.data[15]])
    }

    pub fn sets(&self) -> SetsIterator {
        SetsIterator {
            data: &self.data[16..self.length() as usize],
        }
    }
}
pub struct SetsIterator<'a> {
    data: &'a [u8],
}

impl<'a> Iterator for SetsIterator<'a> {
    type Item = Set<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.data.len() < Set::header_length() {
            None
        } else {
            let len = Set { data: self.data }.length() as usize;
            let set = Set {
                data: &self.data[..len],
            };
            self.data = &self.data[len..];
            Some(set)
        }
    }
}
pub struct Set<'a> {
    data: &'a [u8],
}

impl Set<'_> {
    pub fn header_length() -> usize {
        4
    }

    pub fn id(&self) -> u16 {
        u16::from_be_bytes([self.data[0], self.data[1]])
    }

    pub fn length(&self) -> u16 {
        u16::from_be_bytes([self.data[2], self.data[3]])
    }

    pub fn data(&self) -> &[u8] {
        &self.data[4..]
    }

    pub fn data_records<'a>(
        &'a self,
        template: &'a ipfix::templates::Template,
    ) -> DataRecordsIterator<'a> {
        DataRecordsIterator {
            data: self.data(),
            template,
        }
    }

    pub fn template_records(&self) -> TemplateRecordsIterator {
        TemplateRecordsIterator { data: self.data() }
    }

    pub fn is_template_set(&self) -> bool {
        self.id() == 2
    }

    pub fn is_data_set(&self) -> bool {
        self.id() >= 256
    }
}

pub struct TemplateRecordsIterator<'a> {
    data: &'a [u8],
}

impl<'a> Iterator for TemplateRecordsIterator<'a> {
    type Item = TemplateRecord<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.data.len() < TemplateRecord::header_length() {
            None
        } else {
            let len = {
                let rec = TemplateRecord { data: &self.data };
                let mut fields = rec.fields();
                while let Some(_) = fields.next() {}
                self.data.len() - fields.data.len()
            };
            let rec = TemplateRecord {
                data: &self.data[..len],
            };
            self.data = &self.data[len..];
            Some(rec)
        }
    }
}

pub struct TemplateRecord<'a> {
    data: &'a [u8],
}

impl TemplateRecord<'_> {
    pub fn header_length() -> usize {
        4
    }

    pub fn id(&self) -> u16 {
        u16::from_be_bytes([self.data[0], self.data[1]])
    }

    pub fn field_count(&self) -> u16 {
        u16::from_be_bytes([self.data[2], self.data[3]])
    }

    pub fn data(&self) -> &[u8] {
        &self.data[Self::header_length()..]
    }

    pub fn fields(&self) -> TemplateFieldsIterator {
        TemplateFieldsIterator {
            data: self.data(),
            field_count: self.field_count() as usize,
        }
    }
}

pub struct TemplateFieldsIterator<'a> {
    data: &'a [u8],
    field_count: usize,
}

impl<'a> Iterator for TemplateFieldsIterator<'a> {
    type Item = TemplateField<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.field_count == 0 {
            None
        } else {
            self.field_count -= 1;
            let field = TemplateField { data: &self.data };
            let len = if field.en_bit() { 8 } else { 4 };
            let field = TemplateField {
                data: &self.data[..len],
            };
            self.data = &self.data[len..];
            Some(field)
        }
    }
}

pub struct TemplateField<'a> {
    data: &'a [u8],
}

impl TemplateField<'_> {
    pub fn en_bit(&self) -> bool {
        self.data[0] & 0x80 > 0
    }

    pub fn id(&self) -> u16 {
        u16::from_be_bytes([self.data[0], self.data[1]]) & 0x7FFF
    }

    pub fn length(&self) -> u16 {
        u16::from_be_bytes([self.data[2], self.data[3]])
    }

    pub fn en(&self) -> u32 {
        if !self.en_bit() {
            0
        } else {
            u32::from_be_bytes([self.data[3], self.data[4], self.data[5], self.data[6]])
        }
    }
}

pub struct DataRecordsIterator<'a> {
    data: &'a [u8],
    template: &'a ipfix::templates::Template,
}

impl<'a> Iterator for DataRecordsIterator<'a> {
    type Item = DataRecord<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.template.skip_record(self.data) {
            Some(next_data) => {
                let rec_data = &self.data[..(self.data.len() - next_data.len())];
                self.data = next_data;
                Some(DataRecord {
                    data: rec_data,
                    template: self.template,
                })
            }
            None => None,
        }
    }
}

pub struct DataRecord<'a> {
    data: &'a [u8],
    template: &'a ipfix::templates::Template,
}

impl DataRecord<'_> {
    pub fn fields(&self) -> DataFieldsIterator {
        DataFieldsIterator {
            data: self.data,
            template: self.template,
            field_idx: 0,
        }
    }
}

pub struct DataFieldsIterator<'a> {
    data: &'a [u8],
    template: &'a ipfix::templates::Template,
    field_idx: usize,
}

impl<'a> Iterator for DataFieldsIterator<'a> {
    type Item = DataField<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.field_idx >= self.template.fields.len() {
            None
        } else {
            let field = &self.template.fields[self.field_idx];
            //FIXME: variable length
            let result = DataField {
                data: &self.data[0..field.length as usize],
                template: &field,
            };
            self.data = &self.data[field.length as usize..];
            self.field_idx += 1;
            Some(result)
        }
    }
}

#[derive(Debug)]
pub struct DataField<'a> {
    pub data: &'a [u8],
    pub template: &'a ipfix::templates::TemplateField,
}

impl DataField<'_> {
    pub fn read(&self) -> ipfix::elements::Value {
        //FIXME?
        self.template.element.data_type.reader()(self.template.length, self.data).0
    }
}
