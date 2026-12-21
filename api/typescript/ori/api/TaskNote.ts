import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'

export class TaskNote implements BaboonGeneratedLatest {
    private readonly _text: string;
    private readonly _author: Author;

    constructor(text: string, author: Author) {
        this._text = text
        this._author = author
    }

    public get text(): string {
        return this._text;
    }
    public get author(): Author {
        return this._author;
    }

    public toJSON(): Record<string, unknown> {
        return {
            text: this._text,
            author: this._author
        };
    }

    public with(overrides: {text?: string; author?: Author}): TaskNote {
        return new TaskNote(
            'text' in overrides ? overrides.text! : this._text,
            'author' in overrides ? overrides.author! : this._author
        );
    }

    public static fromPlain(obj: {text: string; author: Author}): TaskNote {
        return new TaskNote(
            obj.text,
            obj.author
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskNote.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskNote.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskNote'
    public baboonTypeIdentifier() {
        return TaskNote.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskNote.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskNote.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskNote.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskNote_JsonCodec {
        return TaskNote_JsonCodec.instance
    }
    public static binCodec(): TaskNote_UEBACodec {
        return TaskNote_UEBACodec.instance
    }
}

export class TaskNote_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskNote): unknown {
        if (this !== TaskNote_JsonCodec.lazyInstance.value) {
          return TaskNote_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "text": value.text,
            "author": Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskNote {
        if (this !== TaskNote_JsonCodec .lazyInstance.value) {
            return TaskNote_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskNote (
            obj["text"] as string,
            Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskNote_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskNote_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskNote'
    public baboonTypeIdentifier() {
        return TaskNote_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskNote_JsonCodec())
    public static get instance(): TaskNote_JsonCodec {
        return TaskNote_JsonCodec.lazyInstance.value
    }
}

export class TaskNote_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskNote, writer: BaboonBinWriter): void {
        if (this !== TaskNote_UEBACodec.lazyInstance.value) {
            TaskNote_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.text);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                Author_UEBACodec.instance.encode(ctx, value.author, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.text);
            Author_UEBACodec.instance.encode(ctx, value.author, writer);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskNote {
        if (this !== TaskNote_UEBACodec .lazyInstance.value) {
            return TaskNote_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const text = BinTools.readString(reader);
        const author = Author_UEBACodec.instance.decode(ctx, reader);
        return new TaskNote(
            text,
            author,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskNote_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskNote_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskNote'
    public baboonTypeIdentifier() {
        return TaskNote_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskNote_UEBACodec())
    public static get instance(): TaskNote_UEBACodec {
        return TaskNote_UEBACodec.lazyInstance.value
    }
}